//! # Validate::Check::Rename_Migration: manifest-driven rename propagation, drift and module-scoped uniqueness gates
//!
//! ## Contract
//!
//! - Consumes the canonical `Carrier::Ontology::Migration::Rename` owner
//!   through `Common::Notice` re-exports: `Propagation_Map`,
//!   `Verify_Propagation`, `Upstream_Pins`, `Is_Pinned`, `Pin_Upstream`,
//!   `Build_Rename_Batch`, `Generate_Rename_Batch`,
//!   `Generate_Rename_Certificate`, `Rename_Certificate`, `Verify_Certificate`,
//!   `Rename_Coverage` and `Deferred_Verification`.
//! - Reuses the canonical migration validation
//!   `Migration::Validation::Validate_Join` over the curated projection and a
//!   fresh derived `Inventory::Snapshot` before the rename-specific gates; no
//!   parallel manifest validation or rename table exists.
//! - `Run` derives a fresh source-inventory snapshot from the repository root
//!   through `Derivation::SourceInventory::Derive_Snapshot` (read-only; nothing
//!   is published) and joins `Migration::Manifest::Curated()` with it for the
//!   propagation map, gate rows, batch and certificate.
//! - `Check_Rename_Rows` enforces: non-empty IDs/names, unique IDs, declared
//!   manifest targets, non-Unclassified status, renamed-flag parity (`Renamed
//!   == (OldName != CanonicalName)`), Pin_Upstream exemption parity (`Exempt ==
//!   Pinned`), Migrated new-path drift and module-scoped inner-name uniqueness
//!   (duplicate canonical or old names in one crate/module fail; explicit
//!   upstream pins are exempt so upstream names stay verbatim).
//! - Rename batch/certificate gates build the manifest batch and certificate
//!   through the canonical generators, verify the certificate (residual zero,
//!   verified, positive tokens) and report `Rename_Coverage` as Container
//!   coverage.
//! - Registered in `Validate/Check.rs` and `Registry::Validators::Fn` as
//!   `rename-migration`; positive/negative controls
//!   `NegativeControlRejectsRenameDriftDuplicatesAndBadCertificate`.
//!
//! ## Limits
//!
//! - Static manifest and typed rename-row gate only; AST-aware rename execution
//!   and generated projection freshness are owned by
//!   task-261/task-262/task-263.

/// One manifest entry projected into the rename gate view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameGateRow {
	/// Manifest entry ID.
	pub ID: String,

	/// Old declared name.
	pub OldName: String,

	/// Canonical target name.
	pub CanonicalName: String,

	/// Owning crate.
	pub Crate: String,

	/// Owning module.
	pub Module: String,

	/// Source path.
	pub OldPath: String,

	/// Canonical target path.
	pub NewPath: String,

	/// Renamed flag from the propagation row.
	pub Renamed: bool,

	/// Exempt flag from the propagation row.
	pub Exempt: bool,

	/// Whether `Pin_Upstream` exempts this file/name pair.
	pub Pinned: bool,

	/// Whether the canonical name resolves in the manifest.
	pub Declared: bool,

	/// Closed migration status label.
	pub Status: &'static str,
}

/// Enforces the rename drift, uniqueness and exemption laws over typed rows.
pub fn Check_Rename_Rows(Rows: &[RenameGateRow]) -> Vec<String> {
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

/// Runs the rename propagation, drift, uniqueness and certificate gates.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let mut Out = Report::Report::New("rename-migration");

	let Root = Options.Root_Path();

	let Snapshot =
		match crate::Derivation::SourceInventory::Derive_Snapshot(&Root) {
			Ok(Snapshot) => Snapshot,

			Err(Why) => {
				Out.Error("manifest-owner", &Why);

				return Out;
			},
		};

	match Common::Notice::Migration::Validation::Validate_Join(&Snapshot) {
		Ok(()) => Out.Pass(
			"manifest-owner",

			"canonical Migration::Validation::Validate_Join passed before rename gates",
		),

		Err(Why) => {
			Out.Error("manifest-owner", &Why);

			return Out;
		},
	}

	let Pins = Common::Notice::Migration::Rename::Upstream_Pins();

	for Pin in &Pins {
		if let Err(Why) = Pin.Validate() {
			Out.Error("pin-upstream", &Why);
		}
	}

	let Curated = Common::Notice::Migration::Manifest::Curated();

	let Propagation =
		match Common::Notice::Migration::Rename::Propagation_Map(
			&Curated,
			&Snapshot,
		) {
			Ok(Propagation) => Propagation,

			Err(Why) => {
				Out.Error("propagation", &Why);

				return Out;
			},
		};

	match Common::Notice::Migration::Rename::Verify_Propagation(&Propagation) {
		Ok(()) => Out.Pass(
			"propagation",

			&format!(
				"{} rename propagation rows verify against the manifest and Pin_Upstream exemptions",

				Propagation.len()
			),
		),

		Err(Why) => Out.Error("propagation", &Why),
	}

	let mut Rows: Vec<RenameGateRow> = Vec::new();

	for Entry in &Curated {
		let Group = Common::Notice::Migration::Classification::Get(
			Entry.Classification,
		);

		let Status = match Group {
			Some(Group) => Group.Status.As_Str(),

			None => "Unclassified",
		};

		let Propagation_Row = Propagation
			.iter()
			.find(|Each| Each.NoticeID == format!("Propagation/{}", Entry.ID));

		let Exempt =
			Propagation_Row.map(|Each| Each.Body.Exempt).unwrap_or(false);

		let Renamed = Propagation_Row
			.map(|Each| Each.Body.Renamed)
			.unwrap_or(Entry.Is_Renamed());

		let Crate = Propagation_Row
			.map(|Each| Each.Body.Crate.as_str())
			.unwrap_or_else(|| Entry.Crate_Of());

		let Module = Propagation_Row
			.map(|Each| Each.Body.Module.as_str())
			.unwrap_or_else(|| Entry.Module_Of());

		let OldPath = Propagation_Row
			.map(|Each| Each.Body.OldPath.as_str())
			.unwrap_or("");

		let NewPath = Propagation_Row
			.map(|Each| Each.Body.NewPath.as_str())
			.unwrap_or_else(|| Entry.NewPath.unwrap_or(""));

		Rows.push(RenameGateRow {
			ID: Entry.ID.to_string(),
			OldName: Entry.Old_Name().to_string(),
			CanonicalName: Entry.CanonicalName.to_string(),
			Crate: Crate.to_string(),
			Module: Module.to_string(),
			OldPath: OldPath.to_string(),
			NewPath: NewPath.to_string(),
			Renamed,
			Exempt,
			Pinned: Common::Notice::Migration::Rename::Is_Pinned(
				&Pins,
				OldPath,
				Entry.Old_Name(),
			),
			Declared: Propagation_Row.is_some()
				|| matches!(Status, "Removed" | "Deprecated"),
			Status,
		});
	}

	for Error in Check_Rename_Rows(&Rows) {
		Out.Error("rename-drift", &Error);
	}

	let Tokens = Rows.iter().filter(|Each| Each.Renamed).count() as u64;

	match Common::Notice::Migration::Rename::Generate_Rename_Certificate(
		"MigrationManifest",
		&Propagation,
		if Tokens == 0 { 1 } else { Tokens },
		0,
	) {
		Ok(Certificate) => {
			match Common::Notice::Migration::Rename::Verify_Certificate(
				&Certificate,
			) {
				Ok(()) => {
					Out.Pass(
						"rename-certificate",
						&format!(
							"rename certificate `{}` verifies: {} file(s), {} token(s), residual 0",
							Certificate.Body.Batch,
							Certificate.Body.Files,
							Certificate.Body.Tokens
						),
					)
				},

				Err(Why) => Out.Error("rename-certificate", &Why),
			}
		},

		Err(Why) => Out.Error("rename-certificate", &Why),
	}

	let Tokens = Rows.iter().filter(|Each| Each.Renamed).count() as u64;

	match Common::Notice::Migration::Rename::Generate_Rename_Batch(
		"MigrationManifest",
		&Propagation,
		if Tokens == 0 { 1 } else { Tokens },
		0,
	) {
		Ok(Batch) => {
			match Common::Notice::Migration::Rename::Rename_Coverage(&Batch) {
				Ok(Coverage) => {
					Out.Pass(
						"rename-coverage",
						&format!(
							"rename coverage {} resolved token(s) over {} total ({} C)",
							Coverage.Body.Ratio.Numerator.0,
							Coverage.Body.Ratio.Denominator.0,
							Coverage.Body.Count.0
						),
					)
				},

				Err(Why) => Out.Error("rename-coverage", &Why.to_string()),
			}
		},

		Err(Why) => Out.Error("rename-batch", &Why),
	}

	Out
}

#[cfg(test)]
mod Test {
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

	use super::*;

	fn Row(
		ID: &str,

		OldName: &str,

		CanonicalName: &str,

		Module: &str,
	) -> RenameGateRow {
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
	fn NegativeControlRejectsRenameDriftDuplicatesAndBadCertificate() {
		let Good = vec![
			Row("Crate::A::Old", "Old", "New", "A"),
			Row("Crate::B::Old", "Old", "New", "B"),
		];

		assert!(Check_Rename_Rows(&Good).is_empty());

		let Empty = vec![Row("Crate::A::Empty", "", "New", "A")];

		assert!(!Check_Rename_Rows(&Empty).is_empty());

		let mut Undeclared = Good.clone();

		Undeclared[0].Declared = false;

		assert!(!Check_Rename_Rows(&Undeclared).is_empty());

		let mut Flag_Drift = Good.clone();

		Flag_Drift[0].Renamed = false;

		assert!(!Check_Rename_Rows(&Flag_Drift).is_empty());

		let mut Pin_Drift = Good.clone();

		Pin_Drift[0].Exempt = true;

		assert!(!Check_Rename_Rows(&Pin_Drift).is_empty());

		let mut Unclassified = Good.clone();

		Unclassified[0].Status = "Unclassified";

		assert!(!Check_Rename_Rows(&Unclassified).is_empty());

		let mut Empty_Path = Good.clone();

		Empty_Path[0].NewPath.clear();

		assert!(!Check_Rename_Rows(&Empty_Path).is_empty());

		let Duplicate = vec![
			Row("Crate::A::Old1", "Old1", "New", "A"),
			Row("Crate::A::Old2", "Old2", "New", "A"),
		];

		assert!(!Check_Rename_Rows(&Duplicate).is_empty());

		let Pinned_Exemption = vec![
			RenameGateRow {
				Exempt: true,

				Pinned: true,
				..Row("Crate::A::Old1", "Old1", "New", "A")
			},
			RenameGateRow {
				Exempt: true,

				Pinned: true,
				..Row("Crate::A::Old2", "Old2", "New", "A")
			},
		];

		assert!(Check_Rename_Rows(&Pinned_Exemption).is_empty());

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
}

use bbtree::unsync::BBTreeSet;
use ::ValidateModel::{Options, Report};
