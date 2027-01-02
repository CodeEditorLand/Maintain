//! # Validate::Check::Defines: compile-time define and DCE static checks
//!
//! ## Contract
//!
//! - Sources of truth:
//!   - `Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs`
//!     (`Build::Define::Table`, 11 entries) and its generated TS mirror
//!     `Element/Wind/Source/Configuration/Defines.ts`.
//!   - `Element/Sky/astro.config.ts` `vite.define`: the shared vocabulary, the
//!     baked route (`__LAND_ROUTE__`), the shim level (`__LandTier_Shim__`) and
//!     one `import.meta.env.Tier<Capability>` literal per `BakedRoute.Tiers`
//!     key.
//! - Checks:
//!   1. Wind's generated DefineTable equals Common's Rust table (no manual
//!      drift).
//!   2. `ResolveDefines` keeps the `__LAND_DEFINES__` passthrough and emits
//!      literal strings for every kind.
//!   3. Sky's `define` block spreads `ResolveDefines`, emits `__LAND_ROUTE__`,
//!      `__LandTier_Shim__` (with a `None` fallback) and the Tier map derived
//!      from the static `BakedRoute.Tiers` table.
//!   4. Client runtime modules never read `process.env` or dynamic/bracket
//!      `import.meta.env[...]`; dotted `import.meta.env.X` is limited to Vite
//!      built-ins, the shared define keys and `Tier<Capability>`.
//!   5. `globalThis.__LandTiers` reads in runtime modules stay inside a
//!      `__DEV__` guard; only the two build-time route resolvers may read it
//!      ungated.
//! - `MUST` read both define tables through syn/OXC extractors and every client
//!   module through the shared OXC parser; `.astro` files are parsed after
//!   masking to their frontmatter and `<script>` bodies.
//! - `MUST NOT` write anything.
//!
//! ## Limits
//!
//! - A client file that OXC cannot parse is reported as a warning and skipped;
//!   the `--Strict` run fails until it is fixed.
//! - `Tier<Capability>` keys are accepted by spelling (`Tier` + alphanumerics),
//!   matching the JavaScript validator.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::ValidateModel::{
	Options,
	Parse,
	Report,
	Repository::{
		Is_Directory,
		Is_File,
		Line_At,
		Read_Text,
		Relative_To,
		Walk,
		Walk_Options,
	},
};

use Hosted::Scan::Policies::Extension_Policy;

/// Vite built-ins that are always safe to read.
const Vite_Builtins: &[&str] = &["BASE_URL", "DEV", "MODE", "PROD", "SSR"];

/// Build-time Node modules in Sky allowed to read `process.env`.
const Sky_Build_Time_Prefixes: &[&str] = &[
	"Source/Function/Debug/",
	"Source/Function/Shared/",
	"Source/Function/RestBundle/",
	"Source/Shell/RouteShell",
	"Source/pages/",
	"Source/TestHarness/",
];

/// Modules that run only at build time and may read injected tiers ungated.
const Build_Only_Tier_Readers: &[&str] = &[
	"Element/Wind/Source/Configuration/Route/Resolve/ResolveRoute.ts",
	"Element/Wind/Source/Configuration/Route/Resolve/TiersOf.ts",
];

/// Client source trees scanned for env access.
struct Client_Tree {
	Directory: &'static str,

	Extensions: &'static [&'static str],

	Forbid_Process_Environment: bool,
}

/// Client trees and their dotted suffix policies: Sky includes Astro
/// components (`Client_Astro_Source`); Wind and Worker use `Client_Source`.
const Client_Trees: &[Client_Tree] = &[
	Client_Tree {
		Directory: "Element/Sky/Source",

		Extensions: Extension_Policy::Client_Astro_Source.Suffixes(),

		Forbid_Process_Environment: true,
	},
	Client_Tree {
		Directory: "Element/Wind/Source",

		Extensions: Extension_Policy::Client_Source.Suffixes(),

		Forbid_Process_Environment: false,
	},
	Client_Tree {
		Directory: "Element/Worker/Source",

		Extensions: Extension_Policy::Client_Source.Suffixes(),

		Forbid_Process_Environment: false,
	},
];

fn Is_Tier_Key(Key: &str) -> bool {
	match Key.strip_prefix("Tier") {
		Some(Rest) => {
			!Rest.is_empty()
				&& Rest.chars().all(|Each| Each.is_ascii_alphanumeric())
		},

		None => false,
	}
}

fn Is_Astro(Path: &std::path::Path) -> bool {
	Path.extension().and_then(|Each| Each.to_str()) == Some("astro")
}

/// Run the compile-time define checks; returns a report.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("defines");

	let Rust_Table_Path = Root.join(
		"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
	);

	let Ts_Table_Path =
		Root.join("Element/Wind/Source/Configuration/Defines.ts");

	let Astro_Path = Root.join("Element/Sky/astro.config.ts");

	// ---- 1. Shared define table: Rust source vs generated TS mirror --------

	let mut Ts_Entries: Vec<Parse::Define::Define_Row::Struct> = Vec::new();

	let mut Environment_Keys: BBTreeSet<String> = BBTreeSet::new();

	if !Is_File(&Rust_Table_Path) {
		Report.Error(
			"read Build::Define::Table",
			&format!("{} is missing", Relative_To(&Root, &Rust_Table_Path)),
		);
	} else {
		let Rust_Text = match Read_Text(&Rust_Table_Path) {
			Ok(Text) => Text,

			Err(Error) => {
				Report.Error("read Build::Define::Table", &Error);

				String::new()
			},
		};

		let Rust_Entries = match Parse::Define::Extract_Rust_Define_Table::Fn(
			&Rust_Text,
			"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
		) {
			Ok(Entries) => Entries,

			Err(Error) => {
				Report.Error("parse Build::Define::Table", &Error);

				Vec::new()
			},
		};

		Report.Check(
			"Build::Define::Table exposes the shared define vocabulary",
			Rust_Entries.len() == 11,
			&format!("found {} entries", Rust_Entries.len()),
		);

		if !Is_File(&Ts_Table_Path) {
			Report.Error(
				"read Wind Defines.ts",
				&format!("{} is missing", Relative_To(&Root, &Ts_Table_Path)),
			);
		} else {
			let Ts_Text = match Read_Text(&Ts_Table_Path) {
				Ok(Text) => Text,

				Err(Error) => {
					Report.Error("read Wind Defines.ts", &Error);

					String::new()
				},
			};

			Ts_Entries = match Parse::Define::Extract_Define_Table::Fn(&Ts_Text) {
				Ok(Entries) => Entries,

				Err(Error) => {
					Report.Error("parse Wind Defines.ts", &Error);

					Vec::new()
				},
			};

			for Entry in &Ts_Entries {
				if let Some(Key) = Entry.Define.strip_prefix("import.meta.env.")
				{
					Environment_Keys.insert(Key.to_string());
				}

				Environment_Keys.insert(Entry.Environment.clone());
			}

			let Rust_Map: BBTreeMap<&str, &Parse::Define::Define_Row::Struct> = Rust_Entries
				.iter()
				.map(|Each| (Each.Define.as_str(), Each))
				.collect();

			let Ts_Map: BBTreeMap<&str, &Parse::Define::Define_Row::Struct> = Ts_Entries
				.iter()
				.map(|Each| (Each.Define.as_str(), Each))
				.collect();

			let Missing: Vec<String> = Rust_Map
				.keys()
				.filter(|Key| !Ts_Map.contains_key(*Key))
				.map(|Key| (*Key).to_string())
				.collect();

			let Extra: Vec<String> = Ts_Map
				.keys()
				.filter(|Key| !Rust_Map.contains_key(*Key))
				.map(|Key| (*Key).to_string())
				.collect();

			let mut Mismatched: Vec<String> = Vec::new();

			for (Define, Rust_Row) in &Rust_Map {
				let Some(Ts_Row) = Ts_Map.get(Define) else {
					continue;
				};

				for (Field, Rust_Value, Ts_Value) in [
					("Env", &Rust_Row.Environment, &Ts_Row.Environment),
					("Default", &Rust_Row.Default, &Ts_Row.Default),
					("Kind", &Rust_Row.Kind, &Ts_Row.Kind),
				] {
					if Rust_Value != Ts_Value {
						Mismatched.push(format!(
							"{Define}.{Field}: rust '{Rust_Value}' != ts '{Ts_Value}'"
						));
					}
				}
			}

			Report.Check(
				"Wind's generated DefineTable mirrors Build::Define::Table (same keys, env, default, kind)",

				Missing.is_empty()
					&& Extra.is_empty()
					&& Mismatched.is_empty()
					&& Rust_Entries.len() == Ts_Entries.len(),

				&format!(
					"missing=[{}] extra=[{}] mismatched=[{}]",

					Missing.join(", "),

					Extra.join(", "),

					Mismatched.join("; ")
				),
			);

			// ResolveDefines invariants: literals at build time, passthrough
			// verbatim.
			let Flags = match Parse::Define::Resolve::Extract_Resolve_Flags::Fn(&Ts_Text) {
				Ok(Flags) => Flags,

				Err(Error) => {
					Report.Error("parse Wind Defines.ts", &Error);

					Parse::Define::Resolve::Resolve_Flags::Struct::default()
				},
			};

			Report.Check(
				"ResolveDefines passes __LAND_DEFINES__ through verbatim via DecodeBoundaryJSON",

				Flags.Environment_Land_Defines && Flags.Decode_Boundary_Raw,

				"",
			);

			Report.Check(
				"ResolveDefines iterates the shared DefineTable",
				Flags.Iterates_Table,
				"",
			);

			Report.Check(
				"ResolveDefines emits __DEV__ as a bare boolean string",
				Flags.Dev_Bare,
				"",
			);

			Report.Check(
				"ResolveDefines emits __INCREMENT__ as a JSON string literal",
				Flags.Increment_JSON,
				"",
			);

			Report.Check(
				"ResolveDefines emits Env defines as JSON.stringify(Env[Row.Env] ?? Row.Default)",

				Flags.Environment_JSON,

				"",
			);
		}
	}

	// ---- 2. Sky astro.config.ts define block ------------------------------

	if !Is_File(&Astro_Path) {
		Report.Error(
			"read Sky astro.config.ts",
			&format!("{} is missing", Relative_To(&Root, &Astro_Path)),
		);
	} else {
		let Astro = match Read_Text(&Astro_Path) {
			Ok(Text) => Text,

			Err(Error) => {
				Report.Error("read Sky astro.config.ts", &Error);

				String::new()
			},
		};

		match Parse::Sky::Extract_Sky_Define_Flags::Fn(&Astro) {
			Ok(None) => {
				Report.Error(
					"Sky astro.config.ts define block",
					"no `define: {` block found",
				)
			},

			Ok(Some(Flags)) => {
				Report.Check(
					"Sky define block spreads ResolveDefines over the build environment (process.env or ReadEnvironment())",

					Flags.Spreads_Resolve,

					"",
				);

				Report.Check(
					"Sky define block emits __LAND_ROUTE__ as JSON.stringify(BakedRoute)",
					Flags.Land_Route,
					"",
				);

				Report.Check(
					"Sky define block emits __LandTier_Shim__ as JSON.stringify(BakedTierShim)",

					Flags.Land_Tier_Shim,

					"",
				);

				Report.Check(
					"Sky define block maps every BakedRoute.Tiers key to import.meta.env.Tier<Capability>",

					Flags.Tier_Entries && Flags.Tier_Template,

					"",
				);
			},

			Err(Error) => Report.Error("parse Sky astro.config.ts", &Error),
		}

		match Parse::Sky::Extract_Sky_Baked_Flags::Fn(&Astro) {
			Ok(Flags) => {
				Report.Check(
					"BakedRoute is resolved at build time from ResolveRoute over the build environment (process.env or ReadEnvironment())",

					Flags.Baked_Route,

					"",
				);

				Report.Check(
					"BakedTierShim falls back to 'None' so a missing shim folds IsEnabled to false",

					Flags.Tier_Shim_Fallback,

					"",
				);
			},

			Err(Error) => Report.Error("parse Sky astro.config.ts", &Error),
		}
	}

	// ---- 3. Client modules: no runtime env reads --------------------------

	let mut Allowed_Environment_Keys: BBTreeSet<String> =
		Vite_Builtins.iter().map(|Each| Each.to_string()).collect();

	Allowed_Environment_Keys.extend(Environment_Keys.iter().cloned());

	let mut Scanned_Files: usize = 0;

	let mut Violations: Vec<String> = Vec::new();

	let mut Env_Candidates: Vec<(bool, String, std::path::PathBuf)> =
		Vec::new();

	for Tree in Client_Trees {
		let Directory = Root.join(Tree.Directory);

		if !Is_Directory(&Directory) {
			continue;
		}

		let Ignore = |Name: &str| ::Boundary::Test_Path::File_Name(Name);

		let Walk_Options = Walk_Options {
			Extensions: Some(Tree.Extensions),

			Ignore_Directories: Hosted::Scan::Policies::Policy::Generated_And_Dist.Skip_Directories(),

			Ignore_File: Some(&Ignore),

			Max_Bytes: None,
		};

		for File in Walk(&Directory, &Walk_Options) {
			let Relative = Relative_To(&Root, &File);

			if ::Boundary::Test_Path::Fn(&Relative) {
				continue;
			}

			Env_Candidates.push((
				Tree.Forbid_Process_Environment,
				Relative,
				File,
			));
		}
	}

	// Each client module is parsed independently; scan concurrently on the
	// shared Maintain pool and fold in walk order below so scanned counts,
	// violations and parse warnings keep the exact sequential order.
	let Scan_Env = |Relative: &str,

	                Forbid: bool,

	                File: &std::path::Path|
	 -> (bool, Vec<String>, Vec<(String, String)>) {
		let Text = match Read_Text(File) {
			Ok(Text) => Text,

			Err(Error) => {
				return (
					false,
					Vec::new(),
					vec![(
						String::from("client file read skipped"),
						format!("{Relative}: {Error}"),
					)],
				);
			},
		};

		let (Parse_Text, Parse_Path) = match Is_Astro(File) {
			true => (Parse::Lexical::Astro_Masked::Fn(&Text), String::from("AstroFile.ts")),

			false => (Text.clone(), Relative.to_string()),
		};

		let mut Violations: Vec<String> = Vec::new();

		let mut Warnings: Vec<(String, String)> = Vec::new();

		if Forbid {
			let Relative_To_Tree =
				Relative.strip_prefix("Element/Sky/").unwrap_or(Relative);

			if !Sky_Build_Time_Prefixes
				.iter()
				.any(|Prefix| Relative_To_Tree.starts_with(*Prefix))
			{
				match Parse::TypeScript::Environment::Extract_Process_Environment::Fn(
					&Parse_Text,
					&Parse_Path,
				) {
					Ok(Offsets) => {
						for Offset in Offsets {
							Violations.push(format!(
								"{Relative}:{} process.env read in a client runtime module",
								Line_At(&Parse_Text, Offset)
							));
						}
					},

					Err(Error) => {
						Warnings.push((
							String::from("client file parse skipped"),
							format!("{Relative}: {Error}"),
						));
					},
				}
			}
		}

		match Parse::TypeScript::Environment::Extract_Import_Meta_Environment::Fn(&Parse_Text, &Parse_Path) {
			Ok(Accesses) => {
				for Access in Accesses {
					let Where = format!(
						"{Relative}:{}",
						Line_At(&Parse_Text, Access.Index)
					);

					match Access.Kind {
						Parse::TypeScript::Environment::Environment_Kind::Enum::Bracket => {
							Violations.push(format!(
								"{Where} bracket import.meta.env[\"{}\"] is forbidden; use a dotted define key",

								Access.Key.unwrap_or_default()
							))
						},

						Parse::TypeScript::Environment::Environment_Kind::Enum::Dynamic => {
							Violations.push(format!(
								"{Where} dynamic import.meta.env[expr] is forbidden; use a statically substituted key"
							))
						},

						Parse::TypeScript::Environment::Environment_Kind::Enum::Dot => {
							let Key = Access.Key.unwrap_or_default();

							if !Allowed_Environment_Keys.contains(&Key)

								&& !Is_Tier_Key(&Key)

							{
								Violations.push(format!(
									"{Where} import.meta.env.{Key} is not a build-time define, Vite built-in or Tier<Capability>"
								));
							}
						},

						Parse::TypeScript::Environment::Environment_Kind::Enum::Bare => {},
					}
				}
			},

			Err(Error) => {
				Warnings.push((
					String::from("client file parse skipped"),
					format!("{Relative}: {Error}"),
				));
			},
		}

		(true, Violations, Warnings)
	};

	let Env_Scans: Vec<(bool, Vec<String>, Vec<(String, String)>)> =
		::Runtime::Pool::Ordered::Fn::Fn(
			&Env_Candidates,
			|(Forbid, Relative, File)| {
				Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(
					Scan_Env(Relative, *Forbid, File),
				)
			},
		)
		.unwrap_or_else(|_| {
			Env_Candidates
				.iter()
				.map(|(Forbid, Relative, File)| {
					Scan_Env(Relative, *Forbid, File)
				})
				.collect()
		});

	for (Scanned, File_Violations, Warnings) in Env_Scans {
		if Scanned {
			Scanned_Files += 1;
		}

		Violations.extend(File_Violations);

		for (Check, Detail) in Warnings {
			Report.Warn(&Check, &Detail);
		}
	}

	Report.Check(
		"client modules were scanned for runtime env reads",
		Scanned_Files > 0,
		&format!("{Scanned_Files} file(s) scanned"),
	);

	if Violations.is_empty() {
		Report.Pass(
			"no forbidden process.env or dynamic/bracket import.meta.env reads in client runtime modules",

			"",
		);
	} else {
		for Violation in Violations.iter().take(40) {
			Report.Error("client runtime env access", Violation);
		}

		if Violations.len() > 40 {
			Report.Error(
				"client runtime env access",
				&format!("… +{} more", Violations.len() - 40),
			);
		}
	}

	// ---- 4. __LandTiers reads stay behind the __DEV__ guard ----------------

	let mut Gating_Violations: Vec<String> = Vec::new();

	let mut Tier_Reads: usize = 0;

	let mut Tier_Candidates: Vec<(String, std::path::PathBuf)> = Vec::new();

	for Tree in Client_Trees {
		let Directory = Root.join(Tree.Directory);

		let Ignore = |Name: &str| ::Boundary::Test_Path::File_Name(Name);

		let Walk_Options = Walk_Options {
			Extensions: Some(Tree.Extensions),

			Ignore_Directories: Hosted::Scan::Policies::Policy::Generated_And_Dist.Skip_Directories(),

			Ignore_File: Some(&Ignore),

			Max_Bytes: None,
		};

		for File in Walk(&Directory, &Walk_Options) {
			let Relative = Relative_To(&Root, &File);

			if ::Boundary::Test_Path::Fn(&Relative) {
				continue;
			}

			if Build_Only_Tier_Readers.contains(&Relative.as_str()) {
				continue;
			}

			Tier_Candidates.push((Relative, File));
		}
	}

	// Each client module's __LandTiers reads are independent; scan
	// concurrently on the shared Maintain pool and fold in walk order below so
	// tier read counts, gating violations and parse warnings keep the exact
	// sequential order.
	let Scan_Tiers = |Relative: &str,

	                  File: &std::path::Path|
	 -> (usize, Vec<String>, Vec<(String, String)>) {
		let Ok(Text) = Read_Text(File) else {
			return (0, Vec::new(), Vec::new());
		};

		if !Text.contains("__LandTiers") {
			return (0, Vec::new(), Vec::new());
		}

		let Stripped = Parse::Lexical::Strip_Comments::Fn(&Text);

		let Masked = Parse::Lexical::Mask_Strings::Fn(&Stripped);

		let (Parse_Text, Parse_Path) = match Is_Astro(File) {
			true => (Parse::Lexical::Astro_Masked::Fn(&Text), String::from("AstroFile.ts")),

			false => (Text.clone(), Relative.to_string()),
		};

		let mut Tier_Reads = 0usize;

		let mut Violations: Vec<String> = Vec::new();

		let mut Warnings: Vec<(String, String)> = Vec::new();

		match Parse::TypeScript::Runtime::Extract_Land_Tiers_Reads::Fn(&Parse_Text, &Parse_Path) {
			Ok(Offsets) => {
				for Offset in Offsets {
					Tier_Reads += 1;

					if !Masked
						.as_bytes()
						.get(Offset.saturating_sub(500)..Offset)
						.unwrap_or(&[])
						.windows(7)
						.any(|Window| Window == b"__DEV__")
					{
						Violations.push(format!(
							"{Relative}:{} reads globalThis.__LandTiers without a __DEV__ guard in the preceding 500 characters",

							Line_At(&Masked, Offset)
						));
					}
				}
			},

			Err(Error) => {
				Warnings.push((
					String::from("client file parse skipped"),
					format!("{Relative}: {Error}"),
				));
			},
		}

		(Tier_Reads, Violations, Warnings)
	};

	let Tier_Scans: Vec<(usize, Vec<String>, Vec<(String, String)>)> =
		::Runtime::Pool::Ordered::Fn::Fn(
			&Tier_Candidates,
			|(Relative, File)| {
				Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(
					Scan_Tiers(Relative, File),
				)
			},
		)
		.unwrap_or_else(|_| {
			Tier_Candidates
				.iter()
				.map(|(Relative, File)| Scan_Tiers(Relative, File))
				.collect()
		});

	for (Count, File_Violations, Warnings) in Tier_Scans {
		Tier_Reads += Count;

		Gating_Violations.extend(File_Violations);

		for (Check, Detail) in Warnings {
			Report.Warn(&Check, &Detail);
		}
	}

	if Gating_Violations.is_empty() {
		Report.Pass(
			&format!(
				"all {Tier_Reads} runtime __LandTiers read(s) are inside a __DEV__ guard (build-time resolvers excluded)"
			),

			"",
		);
	} else {
		for Violation in &Gating_Violations {
			Report.Error("ungated __LandTiers runtime read", Violation);
		}
	}

	Report.Info(
		"define inventory",

		&format!(
			"{} shared define(s), {} allowed env key(s), {Scanned_Files} client file(s) scanned",

			Ts_Entries.len(),

			Environment_Keys.len()
		),
	);

	Report
}
