//! # Validate::Check::Facts: read-only freshness gate for the generated Rest fact tree
//!
//! ## Contract
//!
//! - `Run(Options) -> Report`: checks the typed fact snapshot row
//!   (`Store::Upstream::FactSnapshot`) and the scanned rows in
//!   `Target/Knowledge.redb` through `Facts::Check::Fn`, then byte-compares the
//!   derived artifacts:
//!   - `freshness`: `Facts::Check::Fn` reports the fact snapshot schema,
//!     upstream identity, side-pass input digests, every row's `SourceSHA256`
//!     in the store-backed row-bearing tables (services, commands, channels,
//!     conditions, proxies, and schemas in the deep check) and the sealed
//!     store-table digests;
//!   - `commands-table`: `Commands.rs` equals a fresh emit from the command
//!     rows in `Target/Knowledge.redb`; an exact fresh artifact is accepted
//!     through the derived SourceInventory file digest/byte-length facts when
//!     the snapshot is available, and missing or stale files fall back to the
//!     canonical text read.
//!   - `contribution-registry`: `ContributionRegistry.rs` and
//!     `ContributionRegistry.ts` equal a fresh
//!     `Rest::Fact::Upstream::Contribution::Projection::Store::Check::Fn`
//!     derivation from the current contribution, command, menu, keybinding and
//!     route rows.
//!   - `configuration-model`: `ConfigurationModel.rs` equals a fresh
//!     `Rest::Fact::Upstream::Contribution::ConfigurationModel` derivation from
//!     the current contribution rows.
//!   - Emits one `Error` row per problem plus one `regenerate` row with the
//!     exact regeneration instruction; emits a single `Pass` row when fresh.
//! - `MUST` be read-only: never writes, never runs Rest and never invokes the
//!   facts prelude. The regeneration instruction is the only remediation.
//!
//! ## Limits
//!
//! - It checks the fact-derived `Commands.rs`, contribution gateway artifacts
//!   and configuration model owned by the `facts` gate; other derived tables
//!   (`Keys.rs`, DCE certificates) have their own gates.
//! - Upstream commit drift is skipped when git cannot answer (not a checkout);
//!   per-row source hashes remain authoritative.

/// Read-only fact freshness validator.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let Report = ::Facts::Check::Fn(&Root, true);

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
				::Generator::Fact::Regen_Instruction()
			),
		);
	}

	Commands_Table(&Root, &mut Out);

	Check_Contribution_Registry(&Root, &mut Out);

	Check_Configuration_Model(&Root, &mut Out);

	let Derived = crate::Validate::Check::Fact_Derived_Keys::Run(Options);

	Out.Results.extend(Derived.Results);

	Out
}

/// `Commands.rs` must equal a fresh emit from the current command store rows.
fn Commands_Table(Root: &std::path::Path, Out: &mut Report::Report) {
	const Relative: &str =
		"Element/Mountain/Configuration/Generated/Rest/Commands.rs";

	let Facts = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Facts.is_file() {
		// The freshness rows above already name the missing store.
		return;
	}

	let At = Root.join(Relative);

	let Rendered = match ::MountainComposition::Fact::Commands::Fn::Fn(&Facts) {
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error("commands-table", &Why);

			return;
		},
	};

	let Expected = match Eliminate::Stage::Emit::Form::Fn(
		&At,
		&Rendered,
		::MountainComposition::Fact::Commands::Producer,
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

	let Fresh_From_Facts = crate::Derivation::SourceInventory::Query::Snapshot(Root)
		.ok()
		.and_then(|Snapshot| {
			crate::Derivation::SourceInventory::Query::File_Matches_Text(
				&Snapshot,
				Relative,
				Expected.as_str(),
			)
		}) == Some(true);

	let Committed = if Fresh_From_Facts {
		Ok(std::sync::Arc::<str>::from(Expected.as_str()))
	} else {
		Hosted::Scan::File::Text(&At)
	};

	match Committed {
		Ok(Actual) if Actual.as_ref() == Expected.as_str() => {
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
fn Check_Contribution_Registry(
	Root: &std::path::Path,

	Out: &mut Report::Report,
) {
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

	let Read = |Relative: &str| -> Result<std::sync::Arc<str>, String> {
		Hosted::Scan::File::Text(&Root.join(Relative))
			.map_err(|Why| format!("{Relative}: {Why}"))
	};

	let Rust_Committed = match Read({
		let Eliminated: &str =
			Rest::Fact::Upstream::Contribution::Projection::Constant::Rust_Artifact_Path::Const;

		Eliminated
	}) {
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error("contribution-registry", &Why);

			return;
		},
	};

	let TypeScript_Committed = match Read({
		let Eliminated: &str = Rest::Fact::Upstream::Contribution::Projection::Constant::TypeScript_Artifact_Path::Const;

		Eliminated
	}) {
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error("contribution-registry", &Why);

			return;
		},
	};

	match Rest::Fact::Upstream::Contribution::Projection::Store::Check::Fn(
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

/// `ConfigurationModel.rs` must equal a fresh derivation from the current
/// contribution rows in `Target/Knowledge.redb`.
fn Check_Configuration_Model(Root: &std::path::Path, Out: &mut Report::Report) {
	let Relative =
		Rest::Fact::Upstream::Contribution::ConfigurationModel::Artifact_Path;

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Store.is_file() {
		// The freshness rows above already name the missing store.
		return;
	}

	let Contributions = match Store::Upstream::Contribution::Value(&Store) {
		Ok(Value) => Value,

		Err(Why) => {
			Out.Error(
				"configuration-model",
				&format!(
					"cannot read the contribution fact from Knowledge.redb: \
					 {Why}"
				),
			);

			return;
		},
	};

	let Committed = match Hosted::Scan::File::Text(&Root.join(Relative)) {
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error("configuration-model", &format!("{Relative}: {Why}"));

			return;
		},
	};

	match Rest::Fact::Upstream::Contribution::ConfigurationModel::Check(
		&Contributions,
		&Committed,
	) {
		Ok(()) => {
			Out.Pass(
				"configuration-model",
				"ConfigurationModel.rs equals a fresh derivation from the \
				 current contribution rows",
			)
		},

		Err(Why) => Out.Error("configuration-model", &Why),
	}
}

#[cfg(test)]
mod Tests {
	use ::ValidateModel::Report;

	use super::{Check_Configuration_Model, Check_Contribution_Registry};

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
				ID: String::from("publisher.sample.run"),
				Module: String::from("vs/sample/run.ts"),
				Line: Some(10),
				SourceSHA256: Some(String::from("00")),
				Side: String::from("browser"),
				Derivation: String::from("oxc:toAction"),
			}],
		)
		.expect("seed commands");

		Store::Inventory::Menu::Write(
			&Store,
			&[Store::Inventory::Menu::Type {
				Command: String::from("publisher.sample.run"),
				Group: String::from("1_run"),
				When: String::from("editorTextFocus"),
				Module: String::from("vs/sample/run.ts"),
				Line: Some(30),
			}],
		)
		.expect("seed menus");

		Store::Inventory::Keybinding::Write(
			&Store,
			&[Store::Inventory::Keybinding::Type {
				Command: String::from("publisher.sample.run"),
				Key: String::from("ctrl+shift+r"),
				When: String::from("editorTextFocus"),
				Platform: String::new(),
				Module: String::from("vs/sample/run.ts"),
				Line: Some(31),
			}],
		)
		.expect("seed keybindings");

		Rest::Fact::Upstream::Contribution::Projection::Store::Write::Fn(
			&Root.join("Element/Mountain/Configuration/Generated"),
			&Root.join("Element/Sky/Source/Generated"),
			&Store,
			&Contributions,
		)
		.expect("write fresh contribution registry");

		Rest::Fact::Upstream::Contribution::ConfigurationModel::Write(
			&Root.join("Element/Mountain/Configuration/Generated"),
			&Store,
			&Contributions,
		)
		.expect("write fresh configuration model");

		let mut Fresh = Report::Report::New("facts");

		Check_Contribution_Registry(&Root, &mut Fresh);

		Check_Configuration_Model(&Root, &mut Fresh);

		assert!(Fresh.Ok(false), "{:?}", Fresh.Results);

		std::fs::write(
			Root.join(
				Rest::Fact::Upstream::Contribution::Projection::Constant::Rust_Artifact_Path::Const,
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

		std::fs::write(
			Root.join(
				Rest::Fact::Upstream::Contribution::ConfigurationModel::Artifact_Path,
			),

			"stale",
		)
		.expect("write stale configuration model");

		let mut Stale_Model = Report::Report::New("facts");

		Check_Configuration_Model(&Root, &mut Stale_Model);

		assert!(
			!Stale_Model.Ok(false),
			"a stale configuration model must fail the gate"
		);

		assert!(Stale_Model.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "configuration-model"
		}));

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use ::ValidateModel::{Options, Report};
