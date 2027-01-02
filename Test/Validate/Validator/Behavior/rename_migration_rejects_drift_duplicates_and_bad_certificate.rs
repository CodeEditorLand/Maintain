//! # Test::Validate::Validator::Behavior::rename_migration_rejects_drift_duplicates_and_bad_certificate: retired rename-migration gate behavior as a normal test
//!
//! ## Contract
//!
//! - Preserves the behavior of the retired `rename-migration` validator as a
//!   synthetic-fixture normal test: the pure rename-gate row law (empty IDs/names,
//!   unique IDs, declared targets, non-Unclassified status, renamed-flag parity,
//!   Pin_Upstream exemption parity, Migrated new-path drift and module-scoped
//!   inner-name uniqueness with upstream-pin exemptions) plus the canonical
//!   Carrier rename batch/certificate/coverage negative controls.
//! - Uses the one canonical `Carrier::Ontology::Migration::Rename` owner through
//!   `Common::Notice`; no source-text scan and no count pins.
//!
//! ## Limits
//!
//! - Synthetic typed rows only; the retired validator's live inventory join and
//!   repository gates are covered by `Ontology_Classification`, `Gate` and the
//!   Carrier migration tests.

/// One curated rename-gate row projected into the drift/uniqueness view.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RenameGateRow {
	/// Curated entry ID.
	ID: String,

	/// Old declared name.
	OldName: String,

	/// Canonical target name.
	CanonicalName: String,

	/// Owning crate.
	Crate: String,

	/// Owning module.
	Module: String,

	/// Source path.
	OldPath: String,

	/// Canonical target path.
	NewPath: String,

	/// Renamed flag from the propagation row.
	Renamed: bool,

	/// Exempt flag from the propagation row.
	Exempt: bool,

	/// Whether Pin_Upstream exempts this file/name pair.
	Pinned: bool,

	/// Whether the canonical name resolves in the manifest.
	Declared: bool,

	/// Closed migration status label.
	Status: &'static str,
}

/// Enforces the rename drift, uniqueness and exemption laws over typed rows.
fn check_rename_rows(Rows: &[RenameGateRow]) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let mut Seen_ID: BBTreeSet<String> = BBTreeSet::new();

	let mut Seen_Canonical: BBTreeSet<String> = BBTreeSet::new();

	let mut Seen_Old: BBTreeSet<String> = BBTreeSet::new();

	for Row in Rows {
		if Row.ID.trim().is_empty() {
			Errors.push(String::from(
				"rename-migration: manifest entry has an empty ID",
			));

			continue;
		}

		if !Seen_ID.insert(Row.ID.clone()) {
			Errors.push(format!(
				"rename-migration: entry `{}` is declared twice",
				Row.ID
			));
		}

		if Row.OldName.trim().is_empty() || Row.CanonicalName.trim().is_empty()
		{
			Errors.push(format!(
				"rename-migration: entry `{}` has an empty old or canonical name",
				Row.ID
			));

			continue;
		}

		if !Row.Declared {
			Errors.push(format!(
				"rename-migration: entry `{}` canonical name `{}` does not resolve (manifest drift)",
				Row.ID, Row.CanonicalName
			));
		}

		if Row.Status == "Unclassified" {
			Errors.push(format!(
				"rename-migration: entry `{}` carries Unclassified status (manifest drift)",
				Row.ID
			));
		}

		if Row.Renamed != (Row.OldName != Row.CanonicalName) {
			Errors.push(format!(
				"rename-migration: entry `{}` renamed flag {} disagrees with old `{}` vs canonical `{}` (drift)",
				Row.ID, Row.Renamed, Row.OldName, Row.CanonicalName
			));
		}

		if Row.Exempt != Row.Pinned {
			Errors.push(format!(
				"rename-migration: entry `{}` exemption {} disagrees with Pin_Upstream exemption {}",
				Row.ID, Row.Exempt, Row.Pinned
			));
		}

		if Row.Status == "Migrated" && Row.NewPath.trim().is_empty() {
			Errors.push(format!(
				"rename-migration: Migrated entry `{}` has an empty canonical path (drift)",
				Row.ID
			));
		}

		if Row.Exempt || Row.Pinned {
			continue;
		}

		let Canonical_Key =
			format!("{}::{}::{}", Row.Crate, Row.Module, Row.CanonicalName);

		if !Seen_Canonical.insert(Canonical_Key) {
			Errors.push(format!(
				"rename-migration: duplicate canonical inner name `{}` in module `{}::{}` (module-scoped uniqueness)",
				Row.CanonicalName, Row.Crate, Row.Module
			));
		}

		let Old_Key = format!("{}::{}::{}", Row.Crate, Row.Module, Row.OldName);

		if !Seen_Old.insert(Old_Key) {
			Errors.push(format!(
				"rename-migration: duplicate old inner name `{}` in module `{}::{}` (module-scoped uniqueness)",
				Row.OldName, Row.Crate, Row.Module
			));
		}
	}

	Errors
}

fn row(ID: &str, OldName: &str, CanonicalName: &str, Module: &str) -> RenameGateRow {
	RenameGateRow {
		ID: ID.to_string(),

		OldName: OldName.to_string(),

		CanonicalName: CanonicalName.to_string(),

		Crate: String::from("Crate"),

		Module: Module.to_string(),

		OldPath: String::from("Crate/Source/Old.rs"),

		NewPath: String::from("Crate/Source/New.rs"),

		Renamed: OldName != CanonicalName,

		Exempt: false,

		Pinned: false,

		Declared: true,

		Status: "Migrated",
	}
}

#[test]
fn rename_migration_rejects_drift_duplicates_and_bad_certificate() {
	use Common::Notice::Migration::Rename::{
		Build_Rename_Batch,
		Deferred_Verification,
		Is_Pinned,
		PropagationMapFields,
		Rename_Certificate,
		Rename_Coverage,
		Upstream_Pins,
		Verify_Certificate,
	};

	let Good = vec![
		row("Crate::A::Old", "Old", "New", "A"),
		row("Crate::B::Old", "Old", "New", "B"),
	];

	assert!(check_rename_rows(&Good).is_empty());

	let Empty = vec![row("Crate::A::Empty", "", "New", "A")];

	assert!(!check_rename_rows(&Empty).is_empty());

	let mut Undeclared = Good.clone();

	Undeclared[0].Declared = false;

	assert!(!check_rename_rows(&Undeclared).is_empty());

	let mut Flag_Drift = Good.clone();

	Flag_Drift[0].Renamed = false;

	assert!(!check_rename_rows(&Flag_Drift).is_empty());

	let mut Pin_Drift = Good.clone();

	Pin_Drift[0].Exempt = true;

	assert!(!check_rename_rows(&Pin_Drift).is_empty());

	let mut Unclassified = Good.clone();

	Unclassified[0].Status = "Unclassified";

	assert!(!check_rename_rows(&Unclassified).is_empty());

	let mut Empty_Path = Good.clone();

	Empty_Path[0].NewPath.clear();

	assert!(!check_rename_rows(&Empty_Path).is_empty());

	let Duplicate = vec![
		row("Crate::A::Old1", "Old1", "New", "A"),
		row("Crate::A::Old2", "Old2", "New", "A"),
	];

	assert!(!check_rename_rows(&Duplicate).is_empty());

	let Pinned_Exemption = vec![
		RenameGateRow {
			Exempt: true,

			Pinned: true,
			..row("Crate::A::Old1", "Old1", "New", "A")
		},
		RenameGateRow {
			Exempt: true,

			Pinned: true,
			..row("Crate::A::Old2", "Old2", "New", "A")
		},
	];

	assert!(check_rename_rows(&Pinned_Exemption).is_empty());

	let Pins = Upstream_Pins();

	assert!(Is_Pinned(
		&Pins,
		"Element/Wind/Source/Types/Rest/Generated/base/common/uri.d.ts",
		"UriComponents"
	));

	assert!(!Is_Pinned(
		&Pins,
		"Element/Wind/Source/Types/Rest/Generated/base/common/uri.d.ts",
		"Other"
	));

	let Propagation_Row =
		Common::Notice::Migration::Rename::PropagationMap::From_Body(
			"Propagation/Crate::A::Old".to_string(),
			PropagationMapFields::Struct {
				OldName: String::from("Old"),
				CanonicalName: String::from("New"),
				Crate: String::from("Crate"),
				Module: String::from("A"),
				OldPath: String::from("Crate/Source/Old.rs"),
				NewPath: String::from("Crate/Source/New.rs"),
				Renamed: true,
				Exempt: false,
			},
		);

	let Rows = vec![Propagation_Row];

	assert!(Build_Rename_Batch("batch", &Rows, 2, 1).is_err());

	let Batch =
		Build_Rename_Batch("batch", &Rows, 2, 0).expect("verified batch");

	assert!(Rename_Coverage(&Batch).is_ok());

	let Certificate = Rename_Certificate(&Batch, Deferred_Verification());

	assert!(Verify_Certificate(&Certificate).is_ok());

	let Unverified =
		Common::Notice::Migration::Rename::Generate_Rename_Certificate(
			"batch", &Rows, 2, 1,
		);

	assert!(Unverified.is_err());

	let Empty_Certificate =
		Common::Notice::Migration::Rename::Generate_Rename_Certificate(
			"batch", &Rows, 0, 0,
		);

	assert!(Empty_Certificate.is_err());
}

use bbtree::unsync::BBTreeSet;
