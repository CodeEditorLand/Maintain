//! # Validate::Check::Bundle_DCE: post-build bundle budget and DCE marker check
//!
//! ## Contract
//!
//! - Scans built Sky/Rest Static assets (when present) for:
//!   - budget: total JS bytes, largest files, optional `--MaxTotalBytes` and
//!     `--MaxFileBytes` gates;
//!   - dead-code-elimination markers that must not survive into a product
//!     client bundle: `globalThis.__LandTiers` / `.__LandTiers`, the
//!     `__LAND_DEFINES__` provider-map key, unresolved `import.meta.env`, and
//!     `process.env`.
//! - The build output is optional: with no artifacts the check reports a skip
//!   (or fails with `--Require`). Marker hits are warnings by default because
//!   the tree may hold a debug build; `--Strict` or `--Production` makes them
//!   fail.
//! - `MUST` report every oversized asset and every marker hit, not stop at the
//!   first (mechanism: collect vectors then iterate).
//! - `MUST NOT` write anything (mechanism: read-only helpers only).
//!
//! ## Limits
//!
//! - Assets above 40 MiB are skipped by the walk and not marker-scanned.
//! - Markers are counted with Rust `regex` over the built text; built output is
//!   already compiled/minified, so there is no AST to parse.
//! - `--Dir` is resolved against the repository root like the JavaScript
//!   validator's `resolve(Root, Directory)`.

use ::ValidateModel::{
	Options,
	Report,
	Repository::{
		Human_Bytes,
		Is_Directory,
		Read_Text,
		Relative_To,
		Resolve,
		Walk,
		Walk_Options,
	},
};

/// Built output directories, relative to the repository root.
pub const Default_Directories:&[&str] =
	&["Element/Sky/Target/Static", "Element/Rest/Target/Static"];

/// Markers that should be folded out of a product client bundle.
const Forbidden_Markers:&[(&str, &str, &str)] = &[
	(
		"runtime_tiers_injection",

		r"(?:globalThis\s*\.\s*|\.)__LandTiers\b",

		"globalThis.__LandTiers must be folded out by the __DEV__ guard",
	),

	(
		"provider_define_map",

		r"__LAND_DEFINES__",

		"the __LAND_DEFINES__ provider map is build-time only",
	),

	(
		"unresolved_import_meta_env",

		r"import\.meta\.env",

		"import.meta.env must be statically replaced by the bundler define",
	),

	(
		"process_env_in_client",

		r"\bprocess\.env\b",

		"client modules must not read process.env",
	),
];

fn Parse_Budget(Value:Option<&String>) -> Option<f64> {

	Value.map(|Each| Each.trim().parse::<f64>().unwrap_or(f64::NAN))
}

/// Run the bundle DCE/budget check; returns a report.
pub fn Run(Options:&Options::ValidateModelOptionsRow) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("bundle-dce");

	let Explicit:Option<Vec<std::path::PathBuf>> = Options
		.Directory
		.as_ref()
		.map(|Directory| vec![Resolve(&Root, Directory)]);

	let Directories:Vec<std::path::PathBuf> = match &Explicit {
		Some(Explicit) => {
			Explicit.iter().filter(|Each| Is_Directory(Each)).cloned().collect()
		},

		None => {
			Default_Directories
				.iter()
				.map(|Each| Root.join(Each))
				.filter(|Each| Is_Directory(Each))
				.collect()
		},
	};

	let Strict = Options.Strict || Options.Production;

	let Max_Total_Bytes = Parse_Budget(Options.Max_Total_Bytes.as_ref());

	let Max_File_Bytes = Parse_Budget(Options.Max_File_Bytes.as_ref());

	if Directories.is_empty() {
		if Options.Require {
			let Listed = match &Explicit {
				Some(Explicit) => {
					Explicit
						.iter()
						.map(|Each| Relative_To(&Root, Each))
						.collect::<Vec<String>>()
						.join(", ")
				},

				None => Default_Directories.join(", "),
			};

			Report.Error(
				"built Sky/Rest Static output",

				&format!(
					"no build output found at {Listed}; --Require was set"
				),
			);
		} else {
			Report.Info(
				"built Sky/Rest Static output",

				"none present; bundle budget/DCE marker scan skipped (run after a build)",
			);
		}

		return Report;
	}

	let Regexes:Vec<Option<regex::Regex>> = Forbidden_Markers
		.iter()
		.map(|(_, Pattern, _)| Hosted::Regex::Compile::Fn(Pattern).ok())
		.collect();

	let mut Candidates:Vec<std::path::PathBuf> = Vec::new();

	for Directory in &Directories {
		let Walk_Options = Walk_Options {
			Extensions:Some(&[".js", ".mjs", ".html"]),

			Ignore_Directories:&["node_modules", "Target", "assets/maps"],

			Ignore_File:None,

			Max_Bytes:Some(40 * 1024 * 1024),
		};

		for File in Walk(Directory, &Walk_Options) {
			Candidates.push(File);
		}
	}

	// Each built asset is measured, read and marker-scanned independently; run
	// concurrently on the shared Maintain pool and fold in walk order below so
	// the size list, totals and marker hits keep the sequential order.
	let Scans:Vec<(
		bool,

		u64,

		String,

		Vec<(usize, &'static str, String, &'static str)>,
	)> = ::Runtime::Pool::Ordered::Fn::Fn(&Candidates, |File| {
		let Relative = Relative_To(&Root, File);

		let Size = match std::fs::metadata(File) {
			Ok(Metadata) => Metadata.len(),

			Err(_) => {
				return Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>((
					false,

					0,

					Relative,

					Vec::new(),
				));
			},
		};

		let mut Hits:Vec<(usize, &'static str, String, &'static str)> =
			Vec::new();

		if let Ok(Text) = Read_Text(File) {
			for (Index, (ID, _, Why)) in Forbidden_Markers.iter().enumerate() {
				let Some(Regex) = &Regexes[Index] else {
					continue;
				};

				let Count = Regex.find_iter(&Text).count();

				if Count == 0 {
					continue;
				}

				Hits.push((Count, *ID, Relative.clone(), *Why));
			}
		}

		Ok((true, Size, Relative, Hits))
	})
	.unwrap_or_else(|_| {
		Candidates
			.iter()
			.map(|File| {
				let Relative = Relative_To(&Root, File);

				let Size = match std::fs::metadata(File) {
					Ok(Metadata) => Metadata.len(),

					Err(_) => return (false, 0, Relative, Vec::new()),
				};

				let mut Hits:Vec<(usize, &'static str, String, &'static str)> =
					Vec::new();

				if let Ok(Text) = Read_Text(File) {
					for (Index, (ID, _, Why)) in
						Forbidden_Markers.iter().enumerate()

					{
						let Some(Regex) = &Regexes[Index] else {
							continue;
						};

						let Count = Regex.find_iter(&Text).count();

						if Count == 0 {
							continue;
						}

						Hits.push((Count, *ID, Relative.clone(), *Why));
					}
				}

				(true, Size, Relative, Hits)
			})
			.collect()
	});

	let mut Files:Vec<(u64, String)> = Vec::new();

	let mut Total_Bytes:u64 = 0;

	let mut Scanned:usize = 0;

	let mut Hits:Vec<(usize, &str, String, &str)> = Vec::new();

	for (Has_Metadata, Size, Relative, File_Hits) in Scans {
		if !Has_Metadata {
			continue;
		}

		Files.push((Size, Relative));

		Total_Bytes += Size;

		Scanned += 1;

		Hits.extend(File_Hits);
	}

	if Scanned == 0 {
		let Listed = Directories
			.iter()
			.map(|Each| Relative_To(&Root, Each))
			.collect::<Vec<String>>()
			.join(", ");

		Report.Info(
			"bundle scan",

			&format!("no .js/.mjs/.html assets under {Listed}"),
		);

		return Report;
	}

	let mut Largest = Files.clone();

	Largest.sort_by(|A, B| B.0.cmp(&A.0));

	let Largest = Largest
		.iter()
		.take(8)
		.map(|Each| format!("{} ({})", Each.1, Human_Bytes(Each.0)))
		.collect::<Vec<String>>()
		.join(", ");

	Report.Info(
		"bundle size",

		&format!(
			"{Scanned} asset(s), {} total; largest: {Largest}",

			Human_Bytes(Total_Bytes)
		),
	);

	if let Some(Max) = Max_Total_Bytes {
		let Raw = Options.Max_Total_Bytes.as_deref().unwrap_or("");

		if !Max.is_finite() || Max <= 0.0 {
			Report.Error("--MaxTotalBytes", &format!("invalid value '{Raw}'"));
		} else if Total_Bytes as f64 > Max {
			Report.Error(
				"bundle total budget",

				&format!(
					"{Total_Bytes} bytes > budget {Max} bytes ({} vs {})",

					Human_Bytes(Total_Bytes),

					Human_Bytes(Max as u64)
				),
			);
		} else {
			Report.Pass(
				&format!(
					"bundle total {} within budget {}",

					Human_Bytes(Total_Bytes),

					Human_Bytes(Max as u64)
				),

				"",
			);
		}
	}

	if let Some(Max) = Max_File_Bytes {
		let Raw = Options.Max_File_Bytes.as_deref().unwrap_or("");

		if !Max.is_finite() || Max <= 0.0 {
			Report.Error("--MaxFileBytes", &format!("invalid value '{Raw}'"));
		} else {
			let Over:Vec<&(u64, String)> =
				Files.iter().filter(|Each| Each.0 as f64 > Max).collect();

			if Over.is_empty() {
				Report.Pass(
					&format!(
						"every asset is within the per-file budget {}",

						Human_Bytes(Max as u64)
					),

					"",
				);
			} else {
				for Each in Over {
					Report.Error(
						"bundle per-file budget",

						&format!(
							"{}: {} > {}",

							Each.1,

							Human_Bytes(Each.0),

							Human_Bytes(Max as u64)
						),
					);
				}
			}
		}
	}

	if Hits.is_empty() {
		let IDs = Forbidden_Markers
			.iter()
			.map(|(ID, ..)| *ID)
			.collect::<Vec<&str>>()
			.join(", ");

		Report.Pass(
			&format!(
				"no DCE marker ({IDs}) survives in {Scanned} built asset(s)"
			),

			"",
		);
	} else {
		for (Count, ID, Relative, Why) in &Hits {
			let Message = format!("{Relative}: {Count} x {ID} - {Why}");

			if Strict {
				Report.Error("DCE marker survives in bundle", &Message);
			} else {
				Report.Warn(
					"DCE marker survives in bundle (may be a debug build)",

					&Message,
				);
			}
		}
	}

	Report.Info(
		"scan cap",

		"assets above 40 MiB are counted in the directory walk but not marker-scanned",
	);

	Report
}
