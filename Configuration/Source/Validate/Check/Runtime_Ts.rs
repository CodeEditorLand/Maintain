//! # Validate::Check::Runtime_Ts: no runtime TypeScript parsing/transpiling
//!
//! ## Contract
//!
//! - TypeScript → JavaScript conversion must happen at build time (OXC/tsrs are
//!   build tools; the runtime consumes precompiled `Script!` output and baked
//!   defines). This validator derives the facts from the manifests and source,
//!   never from a hand-maintained key list:
//!   1. Dependency closure: walk the NORMAL `[dependencies]` (plus
//!      `[target.*.dependencies]`) of workspace members from `Element/Mountain`
//!      (the runtime binary) and report every parser/compiler-family crate
//!      (`oxc_*`, `tsrs_*`, `Syntactic`, `Style`, `Eliminate`, `Typecheck`,
//!      `Compile`) reachable in the closure, with the chain that pulls it in.
//!      `[build-dependencies]` and `[dev-dependencies]` are not followed.
//!   2. Runtime source: scan `Element/Mountain/Configuration/Source` for calls
//!      into those crates or `Script::Bind(` / `Rest::Transpile`. Non-debug
//!      runtime call sites are errors; debug-host/DebugREPL call sites and the
//!      `Library/Script.rs` wrapper are warnings (confirm they are cfg-gated
//!      out of product builds).
//!   3. Client runtime modules (Sky/Wind/Worker/Cocoon source and Sky Public)
//!      must not import or invoke `typescript`, `@babel/parser`, `@swc/core` or
//!      transpile APIs; and runtime `dependencies` must not ship `typescript`.
//! - `MUST` read Cargo manifests with the `toml` crate, Mountain Rust source
//!   with `syn` (one hit per line in pattern-priority order) and client modules
//!   with the shared OXC parser (`.astro` masked to frontmatter and `<script>`
//!   bodies).
//! - `MUST NOT` write anything.
//!
//! ## Limits
//!
//! - A Rust or TypeScript source file that its parser rejects is reported as a
//!   warning and skipped.
//! - The closure walks workspace members only; external crates are named by the
//!   dependency edge that reaches them but their own manifests are not read.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::ValidateModel::{
	Options,
	Parse,
	Report,
	Repository::{
		Is_Directory,
		Is_File,
		Line_At,
		Read_JSON,
		Read_Text,
		Relative_To,
		Walk,
		Walk_Options,
	},
};

/// Client trees scanned for runtime TS compile/parse APIs.
const Client_Roots: &[&str] = &[
	"Element/Sky/Source",
	"Element/Sky/Public",
	"Element/Wind/Source",
	"Element/Worker/Source",
	"Element/Cocoon/Source",
];

/// Package manifests whose runtime dependencies must not ship TypeScript.
const Runtime_Packages: &[&str] = &[
	"Element/Sky/package.json",
	"Element/Wind/package.json",
	"Element/Worker/package.json",
	"Element/Cocoon/package.json",
	"Element/Rest/package.json",
];

/// Crates whose job is parsing/transpiling/type-checking TypeScript.
fn Is_Parser_Family(Name: &str) -> bool {
	Name.starts_with("oxc_")
		|| Name.starts_with("tsrs_")
		|| matches!(
			Name,
			"Compile" | "Eliminate" | "Style" | "Syntactic" | "Typecheck"
		)
}

fn Is_Astro(Path: &std::path::Path) -> bool {
	Path.extension().and_then(|Each| Each.to_str()) == Some("astro")
}

fn Is_Test_File(Name: &str) -> bool {
	let Lower = Name.to_ascii_lowercase();

	for Marker in [".test.", ".spec."] {
		if let Some(Position) = Lower.rfind(Marker) {
			let Rest = &Lower[Position + Marker.len()..];

			let Rest = Rest
				.strip_prefix('c')
				.or_else(|| Rest.strip_prefix('m'))
				.unwrap_or(Rest);

			let Rest =
				match Rest.strip_prefix('j').or_else(|| Rest.strip_prefix('t'))
				{
					Some(Rest) => Rest,

					None => continue,
				};

			let Rest = match Rest.strip_prefix('s') {
				Some(Rest) => Rest,

				None => continue,
			};

			if Rest.is_empty() || Rest == "x" {
				return true;
			}
		}
	}

	false
}

fn Is_Runtime_Test_Rs(Name: &str) -> bool {
	let Lower = Name.to_ascii_lowercase();

	if !Lower.ends_with(".rs") {
		return false;
	}

	let Stem = &Lower[..Lower.len() - 3];

	Stem == "test"
		|| Stem == "tests"
		|| Stem.ends_with("_test")
		|| Stem.ends_with("_tests")
		|| Stem.ends_with("-test")
		|| Stem.ends_with("-tests")
		|| Stem.ends_with(".test")
		|| Stem.ends_with(".tests")
}

/// Run the runtime TypeScript checks; returns a report.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("runtime-ts");

	// ---- 1. Mountain normal-dependency closure -----------------------------

	let Root_Cargo_Path = Root.join("Cargo.toml");

	let mut Root_Cargo: Option<toml::Value> = None;

	if Is_File(&Root_Cargo_Path) {
		match Read_Text(&Root_Cargo_Path) {
			Ok(Text) => {
				match Parse::TOML(&Text, "Cargo.toml") {
					Ok(Value) => Root_Cargo = Some(Value),

					Err(Error) => Report.Error("parse Cargo.toml", &Error),
				}
			},

			Err(Error) => Report.Error("parse Cargo.toml", &Error),
		}
	}

	let mut Alias_To_Package: BBTreeMap<String, String> = BBTreeMap::new();

	if let Some(Dependencies) = Root_Cargo
		.as_ref()
		.and_then(|Manifest| Manifest.get("workspace"))
		.and_then(|Workspace| Workspace.get("dependencies"))
		.and_then(toml::Value::as_table)
	{
		for (Alias, Spec) in Dependencies {
			let Package_Name = Spec
				.get("package")
				.and_then(toml::Value::as_str)
				.unwrap_or(Alias.as_str())
				.to_string();

			Alias_To_Package.insert(Alias.clone(), Package_Name);
		}
	}

	let Members: Vec<String> = Root_Cargo
		.as_ref()
		.and_then(|Manifest| Manifest.get("workspace"))
		.and_then(|Workspace| Workspace.get("members"))
		.and_then(toml::Value::as_array)
		.map(|Array| {
			Array
				.iter()
				.filter_map(toml::Value::as_str)
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default();

	let mut Crates: BBTreeMap<String, (BBTreeSet<String>, String)> =
		BBTreeMap::new();

	for Member in &Members {
		let Manifest_Path = Root.join(Member).join("Cargo.toml");

		if !Is_File(&Manifest_Path) {
			continue;
		}

		let Ok(Text) = Read_Text(&Manifest_Path) else {
			continue;
		};

		let Manifest = match Parse::TOML(&Text, &format!("{Member}/Cargo.toml"))
		{
			Ok(Value) => Value,

			Err(Error) => {
				Report.Error(&format!("parse {Member}/Cargo.toml"), &Error);

				continue;
			},
		};

		let Some(Package_Name) = Manifest
			.get("package")
			.and_then(|Package| Package.get("name"))
			.and_then(toml::Value::as_str)
			.map(str::to_string)
		else {
			continue;
		};

		let mut Normal_Deps: BBTreeSet<String> = BBTreeSet::new();

		let mut Tables: Vec<&toml::Value> = Vec::new();

		if let Some(Table) = Manifest.get("dependencies") {
			Tables.push(Table);
		}

		if let Some(Targets) =
			Manifest.get("target").and_then(toml::Value::as_table)
		{
			for Target in Targets.values() {
				if let Some(Table) = Target.get("dependencies") {
					Tables.push(Table);
				}
			}
		}

		for Table in Tables {
			let Some(Table) = Table.as_table() else {
				continue;
			};

			for Key in Table.keys() {
				Normal_Deps.insert(
					Alias_To_Package
						.get(Key)
						.cloned()
						.unwrap_or_else(|| Key.clone()),
				);
			}
		}

		Crates.insert(Package_Name, (Normal_Deps, Member.clone()));
	}

	let Start = "Mountain";

	if !Crates.contains_key(Start) {
		Report.Error(
			"Element/Mountain is a workspace member",
			"'Mountain' not found in Cargo.toml [workspace].members",
		);
	} else {
		let mut Parents: BBTreeMap<String, String> = BBTreeMap::new();

		let mut Seen: BBTreeSet<String> = BBTreeSet::new();

		Seen.insert(Start.to_string());

		let mut Queue: std::collections::VecDeque<String> =
			std::collections::VecDeque::new();

		Queue.push_back(Start.to_string());

		while let Some(Current) = Queue.pop_front() {
			let Some((Dependencies, _)) = Crates.get(&Current) else {
				continue;
			};

			for Dependency in Dependencies {
				if !Seen.insert(Dependency.clone()) {
					continue;
				}

				Parents.insert(Dependency.clone(), Current.clone());

				Queue.push_back(Dependency.clone());
			}
		}

		let mut Parser_Hits: Vec<(String, Vec<String>)> = Vec::new();

		for Name in &Seen {
			if !Is_Parser_Family(Name) {
				continue;
			}

			let mut Chain: Vec<String> = Vec::new();

			let mut At = Name.clone();

			loop {
				Chain.push(At.clone());

				match Parents.get(&At) {
					Some(Parent) => At = Parent.clone(),

					None => break,
				}
			}

			Chain.reverse();

			Parser_Hits.push((Name.clone(), Chain));
		}

		if Parser_Hits.is_empty() {
			Report.Pass(
				"Mountain's normal dependency closure contains no TypeScript parser/compiler crate",

				"",
			);
		} else {
			Parser_Hits.sort_by(|A, B| A.0.cmp(&B.0));

			for (Name, Chain) in &Parser_Hits {
				Report.Warn(
					"TypeScript parser crate in Mountain runtime dependency closure",

					&format!(
						"{Name} <- {}; move the use to [build-dependencies] or a build-time precompile so product binaries do not link it",

						Chain.join(" -> ")
					),
				);
			}
		}

		Report.Info(
			"dependency closure",
			&format!(
				"{} crate(s) reachable from Mountain through normal [dependencies]",
				Seen.len()
			),
		);
	}

	// ---- 2. Mountain runtime source calls ----------------------------------

	let Runtime_Source = Root.join("Element/Mountain/Configuration/Source");

	let mut Runtime_Findings: Vec<(String, String, bool, bool, String, usize)> =
		Vec::new();

	let Ignore_Test = |Name: &str| Is_Runtime_Test_Rs(Name);

	let Walk_Options = Walk_Options {
		Extensions: Some(&[".rs"]),

		Ignore_Directories: &[
			"Target",
			"node_modules",
			"Generated",
			"Test",
			"Tests",
			"tests",
			"Documentation",
		],

		Ignore_File: Some(&Ignore_Test),

		Max_Bytes: None,
	};

	let Runtime_Candidates = Walk(&Runtime_Source, &Walk_Options);

	// Each runtime Rust source file is parsed independently; scan concurrently
	// on the shared Maintain pool and fold in walk order below so findings and
	// parse warnings keep the exact sequential order.
	let Runtime_Scans: Vec<
		Option<
			Result<Vec<(String, String, bool, bool, String, usize)>, String>,
		>,
	> = ::Runtime::Pool::Ordered::Fn::Fn(&Runtime_Candidates, |File| {
		let Relative = Relative_To(&Root, File);

		let Scan = match Read_Text(File) {
			Ok(Text) => {
				Some(match Parse::Extract_Runtime_Rust_Hits(&Text) {
					Ok(Hits) => {
						Ok(Hits
							.into_iter()
							.map(|Hit| {
								let Is_Debug_Host = Relative
									.contains("/Binary/Host/Debug/")
									|| Relative
										.contains("/Binary/Host/DebugREPL/");

								let Is_Wrapper =
									Relative.ends_with("/Library/Script.rs");

								(
									Hit.ID,
									Relative.clone(),
									Is_Debug_Host,
									Is_Wrapper,
									Relative.clone(),
									Hit.Line,
								)
							})
							.collect())
					},

					Err(Error) => Err(format!("{Relative}: {Error}")),
				})
			},

			Err(_) => None,
		};

		Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Scan)
	})
	.unwrap_or_else(|_| {
		Runtime_Candidates
			.iter()
			.map(|File| {
				let Relative = Relative_To(&Root, File);

				match Read_Text(File) {
					Ok(Text) => {
						Some(match Parse::Extract_Runtime_Rust_Hits(&Text) {
							Ok(Hits) => {
								Ok(Hits
									.into_iter()
									.map(|Hit| {
										let Is_Debug_Host = Relative
											.contains("/Binary/Host/Debug/")
											|| Relative.contains(
												"/Binary/Host/DebugREPL/",
											);

										let Is_Wrapper = Relative
											.ends_with("/Library/Script.rs");

										(
											Hit.ID,
											Relative.clone(),
											Is_Debug_Host,
											Is_Wrapper,
											Relative.clone(),
											Hit.Line,
										)
									})
									.collect())
							},

							Err(Error) => Err(format!("{Relative}: {Error}")),
						})
					},

					Err(_) => None,
				}
			})
			.collect()
	});

	for Scan in Runtime_Scans {
		let Some(Outcome) = Scan else {
			continue;
		};

		match Outcome {
			Ok(Hits) => Runtime_Findings.extend(Hits),

			Err(Error) => Report.Warn("runtime source parse skipped", &Error),
		}
	}

	if Runtime_Findings.is_empty() {
		Report.Pass(
			"Mountain runtime source has no TypeScript parse/bind/transpile call sites",
			"",
		);
	} else {
		for (ID, Relative, Is_Debug_Host, Is_Wrapper, _, Line) in
			&Runtime_Findings
		{
			let Where = format!("{Relative}:{Line} ({ID})");

			if *Is_Debug_Host {
				Report.Warn(
					"debug-host runtime TypeScript bind",
					&format!(
						"{Where}: confirm this module is cfg-gated out of product builds"
					),
				);
			} else if *Is_Wrapper {
				Report.Warn(
					"runtime TypeScript bind wrapper",

					&format!(
						"{Where}: exposes OXC parse/bind/emit to runtime callers; prefer build-time binding (Build/Scripts.rs)"
					),
				);
			} else {
				Report.Error(
					"runtime TypeScript parse/bind/transpile in product runtime source",
					&Where,
				);
			}
		}
	}

	// ---- 3. Client runtime modules and package dependencies ----------------

	let mut Client_Violations: Vec<String> = Vec::new();

	let mut Client_Files: usize = 0;

	let Ignore_Client = |Name: &str| Is_Test_File(Name);

	let Client_Walk_Options = Walk_Options {
		Extensions: Some(&[
			".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".astro",
		]),

		Ignore_Directories: &[
			"Target",
			"node_modules",
			"Generated",
			"Test",
			"TestHarness",
			"tests",
			"dist",
			"Documentation",
		],

		Ignore_File: Some(&Ignore_Client),

		Max_Bytes: None,
	};

	let mut Client_Candidates: Vec<(String, std::path::PathBuf)> = Vec::new();

	for Root_Relative in Client_Roots {
		let Directory = Root.join(Root_Relative);

		if !Is_Directory(&Directory) {
			continue;
		}

		for File in Walk(&Directory, &Client_Walk_Options) {
			Client_Candidates.push((Relative_To(&Root, &File), File));
		}
	}

	// Each client module is parsed independently; scan concurrently on the
	// shared Maintain pool and fold in walk order below so violation rows,
	// parsed counts and parse warnings keep the exact sequential order.
	let Client_Scans: Vec<Option<(Vec<String>, Option<String>)>> =
		::Runtime::Pool::Ordered::Fn::Fn(
			&Client_Candidates,
			|(Relative, File)| {
				let Scan = match Read_Text(File) {
					Ok(Text) => {
						let (Parse_Text, Parse_Path) = match Is_Astro(File) {
							true => {
								(
									Parse::Astro_Masked(&Text),
									String::from("AstroFile.ts"),
								)
							},

							false => (Text.clone(), Relative.clone()),
						};

						Some(
							match Parse::Extract_Runtime_Ts_Hits(
								&Parse_Text,
								&Parse_Path,
							) {
								Ok(Hits) => {
									(
										Hits.into_iter()
											.map(|Hit| {
												format!(
													"{Relative}:{} {}",
													Line_At(
														&Parse_Text,
														Hit.Index
													),
													Hit.ID
												)
											})
											.collect(),
										None,
									)
								},

								Err(Error) => {
									(
										Vec::new(),
										Some(format!("{Relative}: {Error}")),
									)
								},
							},
						)
					},

					Err(_) => None,
				};

				Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Scan)
			},
		)
		.unwrap_or_else(|_| {
			Client_Candidates
				.iter()
				.map(|(Relative, File)| {
					match Read_Text(File) {
						Ok(Text) => {
							let (Parse_Text, Parse_Path) = match Is_Astro(File)
							{
								true => {
									(
										Parse::Astro_Masked(&Text),
										String::from("AstroFile.ts"),
									)
								},

								false => (Text.clone(), Relative.clone()),
							};

							Some(
								match Parse::Extract_Runtime_Ts_Hits(
									&Parse_Text,
									&Parse_Path,
								) {
									Ok(Hits) => {
										(
											Hits.into_iter()
												.map(|Hit| {
													format!(
														"{Relative}:{} {}",
														Line_At(
															&Parse_Text,
															Hit.Index
														),
														Hit.ID
													)
												})
												.collect(),
											None,
										)
									},

									Err(Error) => {
										(
											Vec::new(),
											Some(format!(
												"{Relative}: {Error}"
											)),
										)
									},
								},
							)
						},

						Err(_) => None,
					}
				})
				.collect()
		});

	for Scan in Client_Scans {
		let Some((Violations, Warning)) = Scan else {
			continue;
		};

		Client_Files += 1;

		Client_Violations.extend(Violations);

		if let Some(Detail) = Warning {
			Report.Warn("client file parse skipped", &Detail);
		}
	}

	Report.Check(
		"client runtime modules were scanned for TypeScript parsing APIs",
		Client_Files > 0,
		&format!("{Client_Files} file(s) scanned"),
	);

	if Client_Violations.is_empty() {
		Report.Pass(
			"no client runtime module imports typescript/@babel/parser/@swc/core or calls a transpile API",

			"",
		);
	} else {
		for Violation in &Client_Violations {
			Report.Error(
				"runtime TypeScript compile/parse in client module",
				Violation,
			);
		}
	}

	for Relative in Runtime_Packages {
		let Path = Root.join(Relative);

		if !Is_File(&Path) {
			continue;
		}

		let Parsed = match Read_JSON(&Path) {
			Ok(Value) => Value,

			Err(Error) => {
				Report.Error(&format!("parse {Relative}"), &Error);

				continue;
			},
		};

		let Dependencies =
			Parsed.get("dependencies").and_then(serde_json::Value::as_object);

		let Offenders: Vec<&str> =
			["typescript", "@babel/parser", "@swc/core", "esbuild"]
				.iter()
				.copied()
				.filter(|Each| {
					Dependencies
						.map(|Map| Map.contains_key(*Each))
						.unwrap_or(false)
				})
				.collect();

		if Offenders.is_empty() {
			Report.Pass(
				&format!(
					"{Relative} runtime dependencies do not ship a TypeScript parser/transpiler"
				),

				"",
			);
		} else {
			for Offender in Offenders {
				Report.Warn(
					"TypeScript parser/transpiler in runtime dependencies",

					&format!(
						"{Relative}: '{Offender}' is a runtime dependency; move it to devDependencies or precompile"
					),
				);
			}
		}
	}

	Report
}
