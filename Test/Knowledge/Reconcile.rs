//! # Maintain::Test::Knowledge::Reconcile: a Plan and an Export that disagree
//!
//! ## Contract
//!
//! - `Reconcile::Fn(<Root>)`: reports no differences for a matching Plan and
//!   Export, and reports `Missing` and `Stale` in both directions when they
//!   disagree.
//! - `MUST` classify a failed receipt as `Failed` and `Missing`, supersede it
//!   after a later success, and reject receipts from another generation, legacy
//!   bare name, foreign projection, drifted artifact or absent artifact.
//! - `Database::Type::Replace(<Tables>, <Entries>)`: removes records the
//!   previous publication selected, leaving one operation record.
//!
//! ## Limits
//!
//! - Writes temporary fixture databases and artifacts through the real
//!   boundary; tests one projection and one operation set at a time.
//! - Does not repair discrepancies or test multiple projections in one root.
//!
//! Test harness: the test functions share the `Root`, `Plan`, `Receipt` and
//! record helper fixtures.
//!
//! Because: the comparison is only useful if it can be wrong in both
//! directions.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::{Path, PathBuf};

use Maintain::{
	Identity::{Digest, Profile},
	Knowledge::{Database, Export, Reader, Reconcile, Record, Scope},
};
use Tabular::Table;

/// The artifact every receipt in these fixtures names, relative to the root.
const Artifact:&str = "Target/Knowledge/Plan/IPCStat.ts";

/// The bytes that artifact holds.
const Body:&[u8] = b"export const stat = 1;\n";

/// Write the artifact and return the digest of its bytes.
fn WriteArtifact(Root:&Path) -> String {
	let Path = Root.join(Artifact);

	std::fs::create_dir_all(
		Path.parent().expect("the artifact has a directory"),
	)
	.expect("the artifact directory is created");

	std::fs::write(&Path, Body).expect("the artifact is written");

	Digest::Type::Fn(Body).Text().to_string()
}

/// One record's canonical bytes.
fn Bytes(Identity:&str) -> Vec<u8> {
	serde_json::to_vec(&serde_json::json!({
		"Identity": Identity,
		"Schema": "Land.Protocol.Operation/0",
	}))
	.expect("the record is serialisable")
}

/// Write a Plan holding these operation identities.
fn Plan(Root:&Path, Identities:&[&str]) {
	let Directory = Root.join("Target/Knowledge/Plan");

	std::fs::create_dir_all(&Directory).expect("the plan directory is created");

	let Store = Database::Type::Fn(&Directory.join("IPC.redb"))
		.expect("the plan opens");

	let Metadata = Record::Metadata::Type {
		Derivation:"Test".to_string(),

		Projection:"IPC".to_string(),

		Schema:Record::Schema.to_string(),

		Scope:Scope::Enum::Plan.Text().to_string(),
	};

	let MetadataBytes =
		serde_json::to_vec(&Metadata).expect("the metadata serialises");

	let mut Entries:Vec<(
		redb::TableDefinition<'static, &'static str, &'static [u8]>,
		&str,
		&[u8],
	)> = vec![(Table::Metadata, Table::MetadataKey, &MetadataBytes)];

	let Values:Vec<(String, Vec<u8>)> = Identities
		.iter()
		.map(|Each| (format!("key:{Each}"), Bytes(Each)))
		.collect();

	for (Key, Value) in &Values {
		Entries.push((Table::Operation, Key.as_str(), Value.as_slice()));
	}

	Store.Publish(&Entries).expect("the plan is published");
}

/// Write an Export holding receipts for these operation identities.
fn Receipt(Root:&Path, Identities:&[&str]) {
	let Attempt = WriteArtifact(Root);

	for Each in Identities {
		let Value = Record::Receipt::Type {
			Artifact:Artifact.to_string(),

			Attempt:Attempt.clone(),

			Bytes:Body.len() as u64,

			Element:"Test".to_string(),

			Evidence:"Test".to_string(),

			Operation:Each.to_string(),

			Projection:Projection(Root),

			Schema:Record::ReceiptSchema.to_string(),

			Status:"Generated".to_string(),
		};

		Export::Fn(Root, &Value).expect("the receipt is written");
	}
}

/// Write a receipt whose status is not a success status.
fn WriteFailedReceipt(Root:&Path, Identity:&str) {
	let Value = Record::Receipt::Type {
		Artifact:"Target/Knowledge/Plan/IPCStat.ts".to_string(),

		Attempt:"attempt".to_string(),

		Bytes:0,

		Element:"Test".to_string(),

		Evidence:"Test".to_string(),

		Operation:Identity.to_string(),

		Projection:Projection(Root),

		Schema:Record::ReceiptSchema.to_string(),

		Status:"Failed".to_string(),
	};

	Export::Fn(Root, &Value).expect("the receipt is written");
}

/// Write a v1 receipt: the family name without a generation.
fn WriteLegacyReceipt(Root:&Path, Identity:&str) {
	let Attempt = WriteArtifact(Root);

	let Value = Record::Receipt::Type {
		Artifact:Artifact.to_string(),

		Attempt,

		Bytes:Body.len() as u64,

		Element:"Test".to_string(),

		Evidence:"Test".to_string(),

		Operation:Identity.to_string(),

		Projection:"IPC".to_string(),

		Schema:Record::ReceiptSchema.to_string(),

		Status:"Generated".to_string(),
	};

	Export::Fn(Root, &Value).expect("the receipt is written");
}

/// Write a receipt that names a different projection.
fn WriteForeignReceipt(Root:&Path, Identity:&str) {
	let Attempt = WriteArtifact(Root);

	let Value = Record::Receipt::Type {
		Artifact:Artifact.to_string(),

		Attempt,

		Bytes:Body.len() as u64,

		Element:"Test".to_string(),

		Evidence:"Test".to_string(),

		Operation:Identity.to_string(),

		Projection:"Other".to_string(),

		Schema:Record::ReceiptSchema.to_string(),

		Status:"Generated".to_string(),
	};

	Export::Fn(Root, &Value).expect("the receipt is written");
}

/// A unique root for one test run.
fn Root(Name:&str) -> PathBuf {
	std::env::temp_dir()
		.join(format!("Maintain-Reconcile-{}-{Name}", std::process::id()))
}

/// The projection string a receipt must carry for the Plan under `Root`.
fn Projection(Root:&Path) -> String {
	Reconcile::Projection(Root).expect("the projection is computable")
}

/// A matching pair reports no difference.
#[test]
fn Matching() {
	let Each = Root("matching");

	let _ = std::fs::remove_dir_all(&Each);

	Plan(&Each, &["A"]);

	Receipt(&Each, &["A"]);

	let Report = Reconcile::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Operation, 1);

	assert_eq!(Report.Receipt, 1);

	assert!(Report.Missing.is_empty());

	assert!(Report.Stale.is_empty());

	let _ = std::fs::remove_dir_all(&Each);
}

/// A disagreeing pair reports both directions.
#[test]
fn Disagreeing() {
	let Each = Root("disagreeing");

	let _ = std::fs::remove_dir_all(&Each);

	Plan(&Each, &["A", "B"]);

	Receipt(&Each, &["C"]);

	let Report = Reconcile::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Missing, vec!["A".to_string(), "B".to_string()]);

	assert_eq!(Report.Stale, vec!["C".to_string()]);

	let _ = std::fs::remove_dir_all(&Each);
}

/// A receipt that reports failure does not satisfy its operation.
#[test]
fn FailedReceipt() {
	let Each = Root("failed");

	let _ = std::fs::remove_dir_all(&Each);

	Plan(&Each, &["A"]);

	WriteFailedReceipt(&Each, "A");

	let Report = Reconcile::Fn(&Each).expect("the pair reconciles");

	assert_eq!(
		Report.Missing,
		vec!["A".to_string()],
		"a failed receipt leaves the operation unsatisfied"
	);

	assert_eq!(Report.Failed, vec!["A".to_string()]);

	assert!(Report.Stale.is_empty());

	assert!(Report.Superseded.is_empty());

	let _ = std::fs::remove_dir_all(&Each);
}

/// A failed attempt followed by a success is history, not a defect.
#[test]
fn SupersededAttempt() {
	let Each = Root("superseded");

	let _ = std::fs::remove_dir_all(&Each);

	Plan(&Each, &["A"]);

	WriteFailedReceipt(&Each, "A");

	Receipt(&Each, &["A"]);

	let Report = Reconcile::Fn(&Each).expect("the pair reconciles");

	assert!(
		Report.Missing.is_empty(),
		"a successful attempt satisfies the operation"
	);

	assert!(
		Report.Failed.is_empty(),
		"the failure is superseded, not outstanding"
	);

	assert_eq!(
		Report.Superseded,
		vec!["A".to_string()],
		"the failed attempt is kept as history"
	);

	let _ = std::fs::remove_dir_all(&Each);
}

/// A receipt from one generation of `IPC` cannot satisfy the next.
#[test]
fn SameNameDifferentGenerationIsRefused() {
	let Each = Root("generation");

	let _ = std::fs::remove_dir_all(&Each);

	Plan(&Each, &["A"]);

	Receipt(&Each, &["A"]);

	let First = Reconcile::Fn(&Each).expect("the pair reconciles");

	assert!(First.Missing.is_empty(), "the first generation is satisfied");

	// The selection changes; the file keeps its name.
	Plan(&Each, &["B"]);

	let Second = Reconcile::Fn(&Each).expect("the pair reconciles");

	assert_eq!(
		Second.Foreign,
		vec!["A".to_string()],
		"the receipt names another generation"
	);

	assert!(
		Second.Missing.contains(&"B".to_string()),
		"the new generation has no receipt"
	);

	let _ = std::fs::remove_dir_all(&Each);
}

/// A v1 receipt names the family without a generation; it is reported.
#[test]
fn BareNameReceiptIsLegacy() {
	let Each = Root("legacy");

	let _ = std::fs::remove_dir_all(&Each);

	Plan(&Each, &["A"]);

	WriteLegacyReceipt(&Each, "A");

	let Report = Reconcile::Fn(&Each).expect("the pair reconciles");

	assert_eq!(
		(Report.Legacy.clone(), Report.Foreign.clone()),
		(vec!["A".to_string()], Vec::new())
	);

	assert_eq!(Report.Missing, vec!["A".to_string()]);

	let _ = std::fs::remove_dir_all(&Each);
}

/// A receipt from another projection never satisfies this Plan.
#[test]
fn ForeignProjection() {
	let Each = Root("foreign");

	let _ = std::fs::remove_dir_all(&Each);

	Plan(&Each, &["A"]);

	WriteForeignReceipt(&Each, "A");

	let Report = Reconcile::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Foreign, vec!["A".to_string()]);

	assert_eq!(
		Report.Missing,
		vec!["A".to_string()],
		"a foreign receipt leaves the operation unsatisfied"
	);

	let _ = std::fs::remove_dir_all(&Each);
}

/// A receipt whose artifact was rewritten no longer qualifies the operation.
#[test]
fn DriftedArtifact() {
	let Each = Root("drifted");

	let _ = std::fs::remove_dir_all(&Each);

	Plan(&Each, &["A"]);

	Receipt(&Each, &["A"]);

	std::fs::write(Each.join(Artifact), "rewritten by another run")
		.expect("the artifact is rewritten");

	let Report = Reconcile::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Drifted, vec!["A".to_string()]);

	assert_eq!(
		Report.Missing,
		vec!["A".to_string()],
		"a drifted artifact leaves the operation unsatisfied"
	);

	let _ = std::fs::remove_dir_all(&Each);
}

/// A receipt whose artifact is absent is unverified, not accepted.
#[test]
fn UnverifiedArtifact() {
	let Each = Root("unverified");

	let _ = std::fs::remove_dir_all(&Each);

	Plan(&Each, &["A"]);

	Receipt(&Each, &["A"]);

	std::fs::remove_file(Each.join(Artifact)).expect("the artifact is removed");

	let Report = Reconcile::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Unverified, vec!["A".to_string()]);

	assert_eq!(Report.Missing, vec!["A".to_string()]);

	let _ = std::fs::remove_dir_all(&Each);
}

/// A complete publication removes the records the previous one selected.
#[test]
fn ReplaceRemovesStaleRecords() {
	let Root = Root("replace");

	let _ = std::fs::remove_dir_all(&Root);

	let Directory = Root.join("Target/Knowledge/Plan");

	std::fs::create_dir_all(&Directory).expect("the plan directory is created");

	let Path = Directory.join("IPC.redb");

	let Store = Database::Type::Fn(&Path).expect("the plan opens");

	let Metadata = Record::Metadata::Type {
		Derivation:"Test".to_string(),

		Projection:"IPC".to_string(),

		Schema:Record::Schema.to_string(),

		Scope:Scope::Enum::Plan.Text().to_string(),
	};

	let MetadataBytes =
		serde_json::to_vec(&Metadata).expect("the metadata serialises");

	let First = Bytes("A");

	Store
		.Replace(
			&[Table::Operation, Table::Metadata],
			&[
				(Table::Metadata, Table::MetadataKey, MetadataBytes.as_slice()),
				(Table::Operation, "key:A", First.as_slice()),
			],
		)
		.expect("the first plan is published");

	let Second = Bytes("B");

	Store
		.Replace(
			&[Table::Operation, Table::Metadata],

			&[
				(Table::Metadata, Table::MetadataKey, MetadataBytes.as_slice()),

				(Table::Operation, "key:B", Second.as_slice()),
			],
		)
		.expect("the second plan is published");

	drop(Store);

	let Plan = Reader::Fn(&Path, Scope::Enum::Plan).expect("the plan reads");

	let Operations = Plan.Each(Table::Operation).expect("the table reads");

	assert_eq!(Operations.len(), 1, "the stale record is gone");

	let _ = std::fs::remove_dir_all(&Root);
}
