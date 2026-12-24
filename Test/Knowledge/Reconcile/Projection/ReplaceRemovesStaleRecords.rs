//! # Test::Knowledge::Reconcile::Projection::ReplaceRemovesStaleRecords: A complete publication removes the records the previous one selected.

use std::path::{Path, PathBuf};

use LibraryMaintain::{
	Identity::{Digest, Profile},
	Knowledge::{Database, Export, Reader, Reconcile, Record, Scope},
};
use Tabular::Table;

/// A complete publication removes the records the previous one selected.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn("replace");

	let _ = std::fs::remove_dir_all(&Root);

	let Directory = Root.join("Target/Knowledge/Plan");

	std::fs::create_dir_all(&Directory).expect("the plan directory is created");

	let Path = Directory.join("IPC.redb");

	let Store = Database::Type::Fn(&Path).expect("the plan opens");

	let Metadata = Record::Metadata::Type {
		Derivation:"Test".to_string(),

		Projection:"IPC".to_string(),

		Schema:Record::Schema::Const.to_string(),

		Scope:Scope::Enum::Plan.Text().to_string(),
	};

	let MetadataBytes =
		serde_json::to_vec(&Metadata).expect("the metadata serialises");

	Store
		.Replace(
			&[Table::Operation, Table::Metadata],
			&[
				(Table::Metadata, Table::MetadataKey, MetadataBytes.as_slice()),
				(Table::Operation, "key:A", crate::Support::Bytes::Fn("A").as_slice()),
			],
		)
		.expect("the first plan is published");

	Store
		.Replace(
			&[Table::Operation, Table::Metadata],
			&[
				(Table::Metadata, Table::MetadataKey, MetadataBytes.as_slice()),
				(Table::Operation, "key:B", crate::Support::Bytes::Fn("B").as_slice()),
			],
		)
		.expect("the second plan is published");

	drop(Store);

	assert_eq!(
		Reader::Fn(&Path, Scope::Enum::Plan)
			.expect("the plan reads")
			.Each(Table::Operation)
			.expect("the table reads")
			.len(),
		1,
		"the stale record is gone"
	);

	let _ = std::fs::remove_dir_all(&Root);
}
