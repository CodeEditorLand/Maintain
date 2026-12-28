//! # Validate::Check::Facts: read-only freshness gate for the generated Rest fact tree
//!
//! ## Contract
//!
//! - `Run(Options) -> Report`: checks the fact snapshot under
//!   `Element/Rest/Generated/Fact` (the remaining side-pass facts, `meta.json`
//!   and the commit manifest) and the scanned rows in `Target/Knowledge.redb`:
//!   - `manifest`: `manifest.json` exists, parses and carries the current
//!     schema;
//!   - `table-*`: every recorded table exists and its SHA-256 matches the
//!     manifest;
//!   - `input-*`: every recorded side-pass input digest matches its file;
//!   - `upstream-commit`: the recorded upstream git HEAD matches the current
//!     checkout when both are known;
//!   - `source-*`: every row's `SourceSHA256` in the store-backed row-bearing
//!     tables (services, commands, channels, conditions, proxies, schemas)
//!     matches the current upstream source file.
//!   - `commands-table`: `Commands.rs` equals a fresh emit from the command
//!     rows in `Target/Knowledge.redb`.
//!   - `contribution-registry`: `ContributionRegistry.rs` and
//!     `ContributionRegistry.ts` equal a fresh
//!     `Rest::Fact::Upstream::Contribution::Projection` derivation from the
//!     current contribution, command, menu, keybinding and route rows.
//!   - Emits one `Error` row per problem plus one `regenerate` row with the
//!     exact regeneration instruction; emits a single `Pass` row when fresh.
//! - `MUST` be read-only: never writes, never runs Rest and never invokes the
//!   facts prelude. The regeneration instruction is the only remediation.
//!
//! ## Limits
//!
//! - It checks the fact-derived `Commands.rs` and contribution gateway
//!   artifacts owned by the `facts` gate; other derived tables (`Keys.rs`, DCE
//!   certificates) have their own gates.
//! - Upstream commit drift is skipped when git cannot answer (not a checkout);
//!   per-row source hashes remain authoritative.

/// Read-only fact freshness validator.
pub fn Run(Options:&Options::Struct) -> Report::Report {

	let Root = Options.Root_Path();

	let Report = crate::Facts::Check::Fn(&Root, true);

	let mut Out = Report::Report::New("facts");

	if Report.Fresh {
		Out.Pass(
			"freshness",

			&format!(
				"manifest/table/input/upstream digests current; {} tables, {} source rows, {} files",

				Report.Tables, Report.Rows, Report.Files
			),
		);
	} else {
		for Problem in &Report.Problems {
			Out.Error(&Problem.Code, &Problem.Detail);
		}

		Out.Error(
			"regenerate",

			&format!(
				"facts are stale ({} problem(s)); regenerate: {}",

				Report.Problems.len(),

				crate::Facts::Regen_Instruction()
			),
		);
	}

	Commands_Table(&Root, &mut Out);

	Check_Contribution_Registry(&Root, &mut Out);

	Out
}

/// `Commands.rs` must equal a fresh emit from the current command store rows.
fn Commands_Table(Root:&std::path::Path, Out:&mut Report::Report) {

	const Relative:&str =
		"Element/Mountain/Configuration/Generated/Rest/Commands.rs";

	let Facts = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Facts.is_file() {
		// The freshness rows above already name the missing store.
		return;
	}

	let At = Root.join(Relative);

	let Rendered =
		match crate::Build::Transaction::Mountain::Fact::Commands::Fn::Fn(
			&Facts,
		) {
			Ok(Text) => Text,

			Err(Why) => {
				Out.Error("commands-table", &Why);

				return;
			},
		};

	let Expected = match Eliminate::Stage::Emit::Form::Fn(
		&At,

		&Rendered,

		crate::Build::Transaction::Mountain::Fact::Commands::Producer,
	) {
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error(
				"commands-table",

				&format!("cannot form the fresh commands table: {Why:?}"),
			);

			return;
		},
	};

	match std::fs::read_to_string(&At) {
		Ok(Actual) if Actual == Expected => {
			Out.Pass(
				"commands-table",

				"Commands.rs equals a fresh emit from the command table in Knowledge.redb",
			)
		},

		Ok(_) => {
			Out.Error(
				"commands-table",

				&format!(
					"{Relative} differs from the current command facts (missing \
				 and stale command ids); regenerate: Maintain Facts; Maintain \
				 Build"
				),
			)
		},

		Err(Why) => {
			Out.Error("commands-table", &format!("{Relative}: {Why}"));
		},
	}
}

/// `ContributionRegistry.rs` and `ContributionRegistry.ts` must equal a fresh
/// derivation from the current contribution, command, menu, keybinding and
/// route rows in `Target/Knowledge.redb`.
fn Check_Contribution_Registry(Root:&std::path::Path, Out:&mut Report::Report) {

	const Rust_Relative:&str =
		Rest::Fact::Upstream::Contribution::Projection::Rust_Artifact_Path;

	const TypeScript_Relative:&str =
		Rest::Fact::Upstream::Contribution::Projection::TypeScript_Artifact_Path;

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Store.is_file() {
		// The freshness rows above already name the missing store.
		return;
	}

	let Contributions = match Store::Upstream::Contribution::Value(&Store) {
		Ok(Value) => Value,

		Err(Why) => {
			Out.Error(
				"contribution-registry",

				&format!(
					"cannot read the contribution fact from Knowledge.redb: \
					 {Why}"
				),
			);

			return;
		},
	};

	let Read = |Relative:&str| -> Result<String, String> {
		std::fs::read_to_string(Root.join(Relative))
			.map_err(|Why| format!("{Relative}: {Why}"))
	};

	let Rust_Committed = match Read(Rust_Relative) {
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error("contribution-registry", &Why);

			return;
		},
	};

	let TypeScript_Committed = match Read(TypeScript_Relative) {
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error("contribution-registry", &Why);

			return;
		},
	};

	match Rest::Fact::Upstream::Contribution::Projection::Check(
		&Root.join("Element/Rest/Generated/Fact"),

		&Store,

		&Contributions,

		&Rust_Committed,

		&TypeScript_Committed,
	) {
		Ok(()) => {
			Out.Pass(
				"contribution-registry",

				"ContributionRegistry.rs and ContributionRegistry.ts equal a \
				 fresh derivation from the current contribution, command, \
				 menu, keybinding and route rows",
			)
		},

		Err(Why) => Out.Error("contribution-registry", &Why),
	}
}

#[cfg(test)]
mod Tests {
	use crate::Validate::Report;

	use super::Check_Contribution_Registry;

	#[test]
	fn Contribution_Registry_Accepts_Fresh_Artifacts_And_Refuses_Stale() {
		let Root = std::env::temp_dir().join(format!(
			"land-validate-facts-contribution-{}",

			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(Root.join("Target")).expect("store dir");

		let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

		let Contributions = serde_json::json!({
			"APIProposals": [],
			"ConfigurationKeys": [],
			"ContextKeys": [],
			"Extensions": [{ "ID": "publisher.sample" }],
			"Scanned": 1,
			"Schema": "Land.VSCodeContributions/1",
			"Skipped": 0,
			"SkippedDirectories": [],
			"ViewContainers": [],
			"Views": [],
			"WorkbenchModules": []
		});

		Rest::Fact::Upstream::Contribution::Write::Fn(&Store, &Contributions)
			.expect("publish contribution rows");

		Store::Contract::Command::Write(
			&Store,

			&[Store::Contract::Command::Type {
				ID:String::from("publisher.sample.run"),
				Module:String::from("vs/sample/run.ts"),
				Line:Some(10),
				SourceSHA256:Some(String::from("00")),
				Side:String::from("browser"),
				Derivation:String::from("oxc:toAction"),
			}],
		)
		.expect("seed commands");

		Store::Inventory::Menu::Write(
			&Store,

			&[Store::Inventory::Menu::Type {
				Command:String::from("publisher.sample.run"),
				Group:String::from("1_run"),
				When:String::from("editorTextFocus"),
				Module:String::from("vs/sample/run.ts"),
				Line:Some(30),
			}],
		)
		.expect("seed menus");

		Store::Inventory::Keybinding::Write(
			&Store,

			&[Store::Inventory::Keybinding::Type {
				Command:String::from("publisher.sample.run"),
				Key:String::from("ctrl+shift+r"),
				When:String::from("editorTextFocus"),
				Platform:String::new(),
				Module:String::from("vs/sample/run.ts"),
				Line:Some(31),
			}],
		)
		.expect("seed keybindings");

		Rest::Fact::Upstream::Contribution::Projection::Write(
			&Root.join("Element/Rest/Configuration/Generated"),

			&Root.join("Element/Sky/Source/Generated"),

			&Root.join("Element/Rest/Generated/Fact"),

			&Store,

			&Contributions,
		)
		.expect("write fresh contribution registry");

		let mut Fresh = Report::Report::New("facts");

		Check_Contribution_Registry(&Root, &mut Fresh);

		assert!(Fresh.Ok(false), "{:?}", Fresh.Results);

		std::fs::write(
			Root.join(
				Rest::Fact::Upstream::Contribution::Projection::Rust_Artifact_Path,
			),

			"stale",
		)
		.expect("write stale artifact");

		let mut Stale = Report::Report::New("facts");

		Check_Contribution_Registry(&Root, &mut Stale);

		assert!(!Stale.Ok(false), "a stale Rust artifact must fail the gate");

		assert!(Stale.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "contribution-registry"
		}));

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use crate::Validate::{Options, Report};
