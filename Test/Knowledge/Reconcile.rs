//! # Knowledge::Reconcile: a Plan and an Export that disagree
//!
//! ## What this is
//!
//! Two databases written by the same code the generator uses, then compared:
//! one matching pair, and one pair where the Plan carries an operation the
//! Export never received and the Export carries a receipt the Plan does not
//! name.
//!
//! ## Why it exists
//!
//! The comparison is only worth having if it can be wrong in both directions.
//! A test that only proves the matching case would pass on a function that
//! returned "no differences" unconditionally.
//!
//! ## What it refuses
//!
//! - A fixture database: both sides are written through the real boundary.
//! - A shared path: each run gets its own root, so a stale file cannot pass.

use std::path::{Path, PathBuf};

use Maintain::{
	Identity::Profile,
	Knowledge::{Database, Export, Reconcile, Record, Scope, Table},
};

/// One record's canonical bytes.
fn Bytes(Identity:&str) -> Vec<u8> {
	serde_json::to_vec(&serde_json::json!({
		"Schema": "Land.Protocol.Operation/0",
		"Identity": Identity,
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
		Schema:Record::SCHEMA.to_string(),

		Scope:Scope::Enum::Plan.Text().to_string(),

		Derivation:"Test".to_string(),

		Projection:"IPC".to_string(),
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
	for Each in Identities {
		let Value = Record::Receipt::Type {
			Schema:Record::RECEIPT_SCHEMA.to_string(),

			Attempt:"attempt".to_string(),

			Element:"Test".to_string(),

			Projection:"IPC".to_string(),

			Operation:Each.to_string(),

			Artifact:"Target/Knowledge/Plan/IPCStat.ts".to_string(),

			Bytes:0,

			Status:"Generated".to_string(),

			Evidence:"Test".to_string(),
		};

		Export::Fn(Root, &Value).expect("the receipt is written");
	}
}

/// Write a receipt whose status is not a success status.
fn WriteFailedReceipt(Root:&Path, Identity:&str) {
	let Value = Record::Receipt::Type {
		Schema:Record::RECEIPT_SCHEMA.to_string(),

		Attempt:"attempt".to_string(),

		Element:"Test".to_string(),

		Projection:"IPC".to_string(),

		Operation:Identity.to_string(),

		Artifact:"Target/Knowledge/Plan/IPCStat.ts".to_string(),

		Bytes:0,

		Status:"Failed".to_string(),

		Evidence:"Test".to_string(),
	};

	Export::Fn(Root, &Value).expect("the receipt is written");
}

/// A unique root for one test run.
fn Root(Name:&str) -> PathBuf {
	std::env::temp_dir()
		.join(format!("Maintain-Reconcile-{}-{Name}", std::process::id()))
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
