//! # Validate::Check::Oxc_Facade: ratchet direct OXC / tsrs / lightningcss imports
//!
//! ## Contract
//!
//! - Production Rust under `Element` and `Substrate` MUST reach OXC AST,
//!   visitors, allocator, spans, codegen, semantic data, transformer, tsrs and
//!   lightningcss through the shared `Syntactic` facade
//!   (`Syntactic::TypeScript::{Oxc, Traverse, Parse, Emit, Rewrite, Bind,
//!   Validate}`), never by importing the upstream crate names directly.
//! - Ratchet rules (fail when the count rises above the checked-in baseline):
//!   - `direct_import_files`: production files with a direct `use
//!     oxc_*|tsrs_*|lightningcss|oxc_sourcemap` (or `extern crate`) line;
//!   - `direct_import_lines`: the number of such direct import lines;
//!   - `ast_visit_files`: production files that still name `oxc_ast_visit`
//!     directly (hard zero: the shared `Traverse` owns `Visit`/`VisitMut`/
//!     `walk`/`walk_mut`);
//!   - `qualified_path_lines`: non-import code lines that name
//!     `oxc_*::|tsrs_*::|lightningcss::|oxc_sourcemap::` inline.
//! - Allowed exceptions: the facade crate itself (`Substrate/Syntactic/`) and
//!   build scripts (`build.rs`, `*/Configuration/Build/*`) when a build script
//!   cannot depend on the facade. Tests (`Test/`, `Tests/`, `tests/`,
//!   `*_test.rs`, `*.test.rs`, ...) and generated/build directories are not
//!   production sources and are skipped.
//! - Baseline update (only after reviewing the reduction): `Maintain Validate
//!   --Only oxc-facade --UpdateBaseline`; the baseline lives at
//!   `Element/Maintain/Configuration/Validate/Baseline/oxc-facade.json`.
//! - `MUST NOT` write unless `Options.Update_Baseline` is true.
//!
//! ## Limits
//!
//! - The scan is a line-oriented Rust scan over production sources: block
//!   comments and `//` lines are ignored, string literals are not parsed (a
//!   documentation or template string naming an upstream crate path is not
//!   counted because the scan only counts `use`/`extern crate` lines and
//!   non-comment code lines with a `crate::` path). Macro-generated imports
//!   inside a `macro_rules!` body are still code lines and are counted.
//! - Direct `Cargo.toml` dependencies are not removed by this gate; removing
//!   them is the follow-up once a crate's import count is zero. This gate keeps
//!   new direct imports from being introduced.

use bbtree::unsync::BBTreeMap;
use ::ValidateModel::{
	Options,
	Report,
	Repository::{
		Is_Directory,
		Is_File,
		Read_JSON,
		Read_Text,
		Relative_To,
		Walk,
		Walk_Options,
		Write_JSON,
	},
};

/// Relative path of the ratchet baseline.
pub const Baseline_Relative: &str =
	"Element/Maintain/Configuration/Validate/Baseline/oxc-facade.json";

/// Production roots scanned by the ratchet.
const Roots: &[&str] = &["Element", "Substrate"];

/// Directories never scanned as production Rust.
const Ignore_Directories: &[&str] = &[
	"Target",
	"node_modules",
	".git",
	"Test",
	"Tests",
	"tests",
	"Generated",
	"dist",
	"Documentation",
	"fixtures",
	".turbo",
	".astro",
	"coverage",
];

/// Allowed direct-toolkit path prefixes (relative POSIX path, reason).
pub const Allowed_Prefixes: &[(&str, &str)] = &[(
	"Substrate/Syntactic/",
	"the Syntactic facade owns the upstream OXC/tsrs/lightningcss dependencies",
)];

/// Ratchet rule names in baseline/report order.
pub const Rule_Names: &[&str] = &[
	"direct_import_files",
	"direct_import_lines",
	"ast_visit_files",
	"qualified_path_lines",
];

/// Scope buckets for the baseline's per-scope file counts.
pub const Scope_Names: &[&str] = &[
	"Element/Rest",
	"Element/Maintain",
	"Element/Other",
	"Substrate",
	"Other",
];

fn Is_Test_File(Name: &str) -> bool {
	let Lower = Name.to_ascii_lowercase();

	Lower == "test.rs"
		|| Lower == "tests.rs"
		|| Lower.ends_with("_test.rs")
		|| Lower.ends_with("_tests.rs")
		|| Lower.ends_with(".test.rs")
		|| Lower.ends_with(".tests.rs")
		|| Lower.ends_with("-test.rs")
		|| Lower.ends_with("-tests.rs")
}

/// Build scripts are the one non-facade exception: they run before the crate
/// and may need a direct OXC dependency when a facade build-dependency is not
/// wanted.
fn Is_Allowed_Build_Script(Relative: &str) -> bool {
	Relative.rsplit('/').next().unwrap_or(Relative) == "build.rs"
		|| Relative.contains("/Configuration/Build/")
}

fn Scope_Of(Relative: &str) -> &'static str {
	let mut Parts = Relative.split('/');

	let First = Parts.next().unwrap_or("");

	match (First, Parts.next().unwrap_or("")) {
		("Element", "Rest") => "Element/Rest",

		("Element", "Maintain") => "Element/Maintain",

		("Element", _) => "Element/Other",

		("Substrate", _) => "Substrate",

		_ => "Other",
	}
}

fn Is_Allowed(Relative: &str) -> bool {
	Allowed_Prefixes.iter().any(|(Prefix, _)| Relative.starts_with(*Prefix))
		|| Is_Allowed_Build_Script(Relative)
}

/// Accumulated ratchet counts for one scan.
#[derive(Debug, Default)]
pub struct Counts {
	/// Files with at least one direct `use`/`extern crate` line.
	pub Direct_Import_Files: usize,

	/// Direct `use`/`extern crate` lines.
	pub Direct_Import_Lines: usize,

	/// Files that still name `oxc_ast_visit` directly.
	pub Ast_Visit_Files: usize,

	/// Non-import code lines with an inline upstream crate path.
	pub Qualified_Path_Lines: usize,

	/// Production files that use the facade (`Oxc`/`Traverse`).
	pub Facade_Files: usize,

	/// Production Rust files scanned.
	pub Files_Scanned: usize,

	/// Files skipped by the allowlist.
	pub Files_Allowed: usize,

	/// Per-scope direct-import file counts.
	pub Scopes: BBTreeMap<String, usize>,

	/// Sample paths for files with direct imports.
	pub Direct_Samples: Vec<String>,

	/// Sample `path:line` entries for inline qualified paths.
	pub Qualified_Samples: Vec<String>,

	/// Sample paths for direct `oxc_ast_visit` files.
	pub Ast_Visit_Samples: Vec<String>,
}

/// Scan one production Rust source and add its counts.
pub fn Scan_Text(Relative: &str, Text: &str, Counts: &mut Counts) {
	// Four fixed patterns compiled once through the shared bounded
	// `Hosted::Regex::Cache` instead of recompiling per scanned file.
	let Ok(Use_Regex) = Hosted::Regex::Cache::Fn(
		r"^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+(?:oxc_[a-z_]+|tsrs_[a-z_]+|lightningcss|oxc_sourcemap)\b",
	) else {
		return;
	};

	let Ok(Extern_Regex) = Hosted::Regex::Cache::Fn(
		r"^\s*extern\s+crate\s+(?:oxc_[a-z_]+|tsrs_[a-z_]+|lightningcss|oxc_sourcemap)\b",
	) else {
		return;
	};

	let Ok(Qualified_Regex) = Hosted::Regex::Cache::Fn(
		r"\b(?:oxc_[a-z_]+|tsrs_[a-z_]+|lightningcss|oxc_sourcemap)::",
	) else {
		return;
	};

	let Ok(Facade_Regex) = Hosted::Regex::Cache::Fn(
		r"Syntactic::TypeScript::(?:Oxc|Traverse|Parse|Emit|Rewrite|Bind|Validate)\b",
	) else {
		return;
	};

	let mut File_Has_Direct = false;

	let mut File_Has_Ast_Visit = false;

	let mut In_Block_Comment = false;

	// Built at runtime so this validator's own source never spells the
	// upstream path it forbids (the scan would otherwise count itself).
	let Ast_Visit_Token = ["oxc_ast_visit", "::"].concat();

	for (Index, Line) in Text.lines().enumerate() {
		let Trimmed = Line.trim();

		if In_Block_Comment {
			if Trimmed.contains("*/") {
				In_Block_Comment = false;
			}

			continue;
		}

		if Trimmed.starts_with("//") {
			continue;
		}

		if Trimmed.starts_with("/*") {
			if !Trimmed.contains("*/") {
				In_Block_Comment = true;
			}

			continue;
		}

		if Use_Regex.is_match(Line) || Extern_Regex.is_match(Line) {
			Counts.Direct_Import_Lines += 1;

			File_Has_Direct = true;

			if Line.contains("oxc_ast_visit") {
				File_Has_Ast_Visit = true;
			}

			continue;
		}

		// Strip a trailing line comment before looking for an inline path so
		// prose in `code // oxc_ast::...` is not counted as code.
		let Code = match Line.find("//") {
			Some(At) => &Line[..At],

			None => Line,
		};

		if Qualified_Regex.is_match(Code) {
			Counts.Qualified_Path_Lines += 1;

			if Code.contains(Ast_Visit_Token.as_str()) {
				File_Has_Ast_Visit = true;
			}

			if Counts.Qualified_Samples.len() < 12 {
				Counts.Qualified_Samples.push(format!(
					"{Relative}:{}: {}",
					Index + 1,
					Trimmed
				));
			}
		}
	}

	if Facade_Regex.is_match(Text) {
		Counts.Facade_Files += 1;
	}

	if File_Has_Direct {
		Counts.Direct_Import_Files += 1;

		if Counts.Direct_Samples.len() < 12 {
			Counts.Direct_Samples.push(Relative.to_string());
		}

		*Counts.Scopes.entry(Scope_Of(Relative).to_string()).or_insert(0) += 1;
	}

	if File_Has_Ast_Visit {
		Counts.Ast_Visit_Files += 1;

		if Counts.Ast_Visit_Samples.len() < 12 {
			Counts.Ast_Visit_Samples.push(Relative.to_string());
		}
	}
}

/// Scan every production Rust source under `Root`.
pub fn Scan(Root: &std::path::Path) -> Counts {
	let mut Counts = Counts::default();

	let Ignore = |Name: &str| Is_Test_File(Name);

	let Walk_Options = Walk_Options {
		Extensions: Some(&[".rs"]),

		Ignore_Directories,

		Ignore_File: Some(&Ignore),

		Max_Bytes: None,
	};

	let mut Candidates: Vec<(String, std::path::PathBuf)> = Vec::new();

	for Directory in Roots {
		let Start = Root.join(Directory);

		if !Is_Directory(&Start) {
			continue;
		}

		for File in Walk(&Start, &Walk_Options) {
			let Relative = Relative_To(Root, &File);

			if Is_Allowed(&Relative) {
				Counts.Files_Allowed += 1;

				continue;
			}

			Candidates.push((Relative, File));
		}
	}

	// Each file's read and regex/token scan is independent; scan concurrently
	// on the shared Maintain pool and merge the per-file counts in walk order
	// below, preserving the 12-sample caps and scope counts of a sequential
	// pass.
	let Outcomes: Vec<Option<Counts>> =
		::Runtime::Pool::Ordered::Fn::Fn(&Candidates, |(Relative, File)| {
			let Outcome = match Read_Text(File) {
				Ok(Text) => {
					let mut Local = Counts::default();

					Scan_Text(Relative, &Text, &mut Local);

					Some(Local)
				},

				Err(_) => None,
			};

			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Outcome)
		})
		.unwrap_or_else(|_| {
			Candidates
				.iter()
				.map(|(Relative, File)| {
					match Read_Text(File) {
						Ok(Text) => {
							let mut Local = Counts::default();

							Scan_Text(Relative, &Text, &mut Local);

							Some(Local)
						},

						Err(_) => None,
					}
				})
				.collect()
		});

	for Outcome in Outcomes {
		let Some(Local) = Outcome else {
			continue;
		};

		Counts.Files_Scanned += 1;

		Counts.Direct_Import_Files += Local.Direct_Import_Files;

		Counts.Direct_Import_Lines += Local.Direct_Import_Lines;

		Counts.Ast_Visit_Files += Local.Ast_Visit_Files;

		Counts.Qualified_Path_Lines += Local.Qualified_Path_Lines;

		Counts.Facade_Files += Local.Facade_Files;

		for (Scope, Count) in Local.Scopes {
			*Counts.Scopes.entry(Scope).or_insert(0) += Count;
		}

		for Sample in Local.Direct_Samples {
			if Counts.Direct_Samples.len() < 12 {
				Counts.Direct_Samples.push(Sample);
			}
		}

		for Sample in Local.Qualified_Samples {
			if Counts.Qualified_Samples.len() < 12 {
				Counts.Qualified_Samples.push(Sample);
			}
		}

		for Sample in Local.Ast_Visit_Samples {
			if Counts.Ast_Visit_Samples.len() < 12 {
				Counts.Ast_Visit_Samples.push(Sample);
			}
		}
	}

	Counts
}

fn Rule_Value(Counts: &Counts, Name: &str) -> usize {
	match Name {
		"direct_import_files" => Counts.Direct_Import_Files,

		"direct_import_lines" => Counts.Direct_Import_Lines,

		"ast_visit_files" => Counts.Ast_Visit_Files,

		"qualified_path_lines" => Counts.Qualified_Path_Lines,

		_ => 0,
	}
}

fn Baseline_Number(
	Rules: &serde_json::Map<String, serde_json::Value>,

	Name: &str,
) -> f64 {
	match Rules.get(Name) {
		Some(serde_json::Value::Number(Number)) => {
			Number.as_f64().unwrap_or(0.0)
		},

		Some(serde_json::Value::String(Text)) => {
			Text.trim().parse::<f64>().unwrap_or(0.0)
		},

		_ => 0.0,
	}
}

/// Run the OXC facade import ratchet; returns a report.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("oxc-facade");

	let Baseline_Path = Root.join(Baseline_Relative);

	let Counts = Scan(&Root);

	Report.Info(
		"rust scan",

		&format!(
			"{} production Rust file(s) scanned; {} file(s) already use the Syntactic facade; {} file(s) skipped by the facade/build-script allowlist",

			Counts.Files_Scanned, Counts.Facade_Files, Counts.Files_Allowed
		),
	);

	if Options.Update_Baseline {
		let mut Rule_Counts = serde_json::Map::new();

		for Name in Rule_Names {
			Rule_Counts.insert(
				(*Name).to_string(),
				serde_json::json!(Rule_Value(&Counts, *Name)),
			);
		}

		let mut Scope_Counts = serde_json::Map::new();

		for Name in Scope_Names {
			Scope_Counts.insert(
				(*Name).to_string(),
				serde_json::json!(
					Counts.Scopes.get(*Name).copied().unwrap_or(0)
				),
			);
		}

		let Value = serde_json::json!({
			"GeneratedBy": "Maintain Validate --Only oxc-facade --UpdateBaseline",
			"Note": "Ratchet for direct oxc_*/tsrs_*/lightningcss/oxc_sourcemap imports outside Substrate/Syntactic. Lowering a count is progress; re-run --UpdateBaseline to lock it in. Tests, generated/build output and allowlisted build scripts are excluded.",
			"Rules": Rule_Counts,
			"Schema": 1,
			"Scopes": Scope_Counts,
		});

		match Write_JSON(&Baseline_Path, &Value) {
			Ok(()) => Report.Info("baseline updated", Baseline_Relative),

			Err(Error) => Report.Error("write ratchet baseline", &Error),
		}

		return Report;
	}

	let mut Rules: Option<serde_json::Map<String, serde_json::Value>> = None;

	if Is_File(&Baseline_Path) {
		match Read_JSON(&Baseline_Path) {
			Ok(Value) => {
				Rules = Some(
					Value
						.get("Rules")
						.and_then(serde_json::Value::as_object)
						.cloned()
						.unwrap_or_default(),
				);
			},

			Err(Error) => Report.Error("parse ratchet baseline", &Error),
		}
	} else {
		Report.Error(
			"ratchet baseline",

			&format!(
				"{Baseline_Relative} is missing; run `Maintain Validate --Only oxc-facade --UpdateBaseline`"
			),
		);
	}

	for Name in Rule_Names {
		let Count = Rule_Value(&Counts, *Name);

		let Allowed = match &Rules {
			Some(Rules) => Baseline_Number(Rules, *Name),

			None => 0.0,
		};

		if Count as f64 > Allowed {
			let Samples = match *Name {
				"direct_import_files" => &Counts.Direct_Samples,

				"qualified_path_lines" => &Counts.Qualified_Samples,

				"ast_visit_files" => &Counts.Ast_Visit_Samples,

				_ => &Counts.Direct_Samples,
			};

			Report.Error(
				&format!("ratchet {Name} regressed"),

				&format!(
					"{Count} > baseline {Allowed} (+{}); import raw toolkits only through `Syntactic::TypeScript::{{Oxc, Traverse}}`; samples: {}",

					Count as f64 - Allowed,

					::ValidateModel::Repository::Sample(Samples, 12)
				),
			);
		} else if (Count as f64) < Allowed {
			Report.Info(
				&format!("ratchet {Name}"),

				&format!(
					"debt reduced: {Count} < baseline {Allowed}; run --UpdateBaseline to lock it in"
				),
			);
		} else {
			Report.Pass(&format!("ratchet {Name} unchanged ({Count})"), "");
		}
	}

	if Counts.Ast_Visit_Files > 0 {
		Report.Error(
			"direct oxc_ast_visit imports remain",

			&format!(
				"use `Syntactic::TypeScript::Traverse::{{Visit, VisitMut, walk, walk_mut}}`; files: {}",

				::ValidateModel::Repository::Sample(
					&Counts.Ast_Visit_Samples,

					12
				)
			),
		);
	} else {
		Report.Pass("no production file imports oxc_ast_visit directly", "");
	}

	Report
}
