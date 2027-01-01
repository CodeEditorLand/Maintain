//! # Knowledge::Ingest::Fn: ingest a fact, replacing the service table

/// Ingest a fact, replacing the service table. Returns how many records were
/// written.
///
/// # Errors
///
/// Returns a message when `Resolve::Load` fails, a service has no `Resolution`,
/// serialisation fails, or the store cannot be opened, created, or replaced.
pub fn Fn(Store: &Path, Facts: &Path) -> Result<usize, String> {
	let Facts_ = M!(Resolve::Load::Fn(Facts) |> Text)?;

	let mut Records: Vec<(String, Vec<u8>)> =
		Vec::with_capacity(Facts_.Services.len());

	for Each in &Facts_.Services {
		let Resolution = Each.Resolution.as_ref().ok_or_else(|| {
			format!(
				"service `{}` has no Resolution; a record without one is an \
				 assertion",
				Each.ID
			)
		})?;

		let Record = Store::Contract::Service::Type {
			Dependents: Each.Dependents,

			Derivation: format!("ingest:{}", Facts.display()),

			ID: Each.ID.clone(),

			Line: None,

			Module: Each.Module.clone(),

			Resolution: Store::Contract::Service::Resolution {
				Evidence: Resolution.Evidence.clone(),

				Key: Resolution.Key.clone(),

				Mechanism: Resolution.Mechanism.clone(),

				Module: Resolution.Module.clone(),
			},

			Side: Each.Side.clone(),

			SourceSHA256: None,

			Symbol: Each.Symbol.clone(),

			Type: String::new(),
		};

		Records.push((
			Record.Key().to_string(),

			M!(Store::Foundation::Family::Codec::Encode(&Record.Key(), &Record) |> Text)?,
		));
	}

	let Metadata = Record::Metadata::RecordMetadata {
		Derivation: format!("ingest:{}", Facts.display()),

		Projection: String::from("services"),

		Schema: Store::Contract::Service::SCHEMA.to_string(),

		Scope: super::Scope::Const.to_string(),
	};

	let MetadataKey = Tabular::Storage::Table::Metadata_For::Fn("services");

	let Metadata_JSON = M!(serde_json::to_value(&Metadata) |> Text)?;

	let MetadataBytes = M!(Store::Foundation::Metadata::Encode(&MetadataKey, &Metadata_JSON) |> Text)?;

	// Open when the store exists, create it when it does not: `create` would
	// truncate a store that already holds something.
	let Database = M!(Take_Ok_Or(
		Database::KnowledgeDatabase::Open(Store),
		Each,
		_,
		M!(Database::KnowledgeDatabase::Fn(Store) |> Text)?
	));

	// Borrow keys and bytes straight from `Records`: `Replace` writes them
	// before `Records` or `MetadataKey` are dropped, so no second copy is
	// needed.
	let mut Borrowed: Vec<(
		TableDefinition<'static, &'static str, &'static [u8]>,
		&str,
		&[u8],
	)> = Vec::with_capacity(Records.len() + 1);

	for (Key, Bytes) in Records.iter() {
		Borrowed.push((Service, Key.as_str(), Bytes.as_slice()));
	}

	Borrowed.push((
		MetadataTable,
		MetadataKey.as_str(),
		MetadataBytes.as_slice(),
	));

	// Replace, not append: a service that left the fact must leave the store.
	M!(Database.Replace(&[Service, MetadataTable], &Borrowed) |> Text)?;

	Ok(Records.len())
}

use std::path::Path;

use redb::TableDefinition;
use Tabular::Storage::Table::{
	Contract::Service::Service::Const as Service,
	Foundation::Identity::Metadata::Const as MetadataTable,
};
use ::Knowledge::{Database, Record};
use ::Resolve;
