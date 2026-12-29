//! # Test::Knowledge::Reconcile::Support::Plan: Write a Plan holding these operation identities.

/// Write a Plan holding these operation identities.
pub(crate) fn Fn(Root:&Path, Identities:&[&str]) {
	let Directory = Root.join("Target/Knowledge/Plan");

	std::fs::create_dir_all(&Directory).expect("the plan directory is created");

	let Store = Database::Type::Fn(&Directory.join("IPC.redb"))
		.expect("the plan opens");

	let Metadata = Record::Metadata::Type {
		Derivation:"Test".to_string(),

		Projection:"IPC".to_string(),

		Schema:Record::Schema::Const.to_string(),

		Scope:Scope::Enum::Plan.Text().to_string(),
	};

	let MetadataBytes =
		serde_json::to_vec(&Metadata).expect("the metadata serialises");

	let mut Entries:Vec<(
		redb::TableDefinition<'static, &'static str, &'static [u8]>,
		&str,
		&[u8],
	)> = vec![(
		Table::Foundation::Identity::Metadata::Const,
		Table::Foundation::Identity::MetadataKey::Const,
		&MetadataBytes,
	)];

	let Values:Vec<(String, Vec<u8>)> = Identities
		.iter()
		.map(|Each| (format!("key:{Each}"), crate::Support::Bytes::Fn(Each)))
		.collect();

	for (Key, Value) in &Values {
		Entries.push((
			Table::Structure::Record::Operation::Const,
			Key.as_str(),
			Value.as_slice(),
		));
	}

	Store.Publish(&Entries).expect("the plan is published");
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
