//! # Knowledge::Ingest: put a fact into the store, durably
//!
//! ## Contract
//!
//! - `Fn(Store, Facts) -> Result<usize, String>`: loads the services fact
//!   through `Resolve::Load`, writes one `Service` record per service plus
//!   metadata, and replaces the `Service` and `Metadata` tables in one
//!   transaction; returns how many service records were written.
//! - `Show(Store) -> Result<(usize, Vec<String>), String>`: returns the service
//!   record count and sorted keys, or refuses an absent store.
//! - `Scope` is the scope string (`global`) written in the metadata.
//! - Refuses a service without `Resolution` (mechanism: `Result<_, String>`).
//! - Refuses an absent store in `Show` (mechanism: `Store.is_file` guard
//!   returns `Result`).
//!
//! ## Limits
//!
//! - Does not validate the fact schema itself; `Resolve::Load` owns loading and
//!   schema validation.
//! - Does not preserve fields outside the mapped `Service` record; `Line`,
//!   `SourceSha256` and `Type` are written as `None`/empty.
//! - Does not merge with existing rows; `Replace` removes service rows missing
//!   from the fact.
//!
//! Cohesive mechanism: `Fn` and `Show` share the services fact and store
//! contract.

use std::path::Path;

use redb::TableDefinition;

use Tabular::Table;

use crate::{
	Knowledge::{Database, ReadOnly, Record},
	Resolve,
};

/// The scope a store written by this verb declares.
pub const Scope:&str = "global";

/// Ingest a fact, replacing the service table. Returns how many records were
/// written.
///
/// # Errors
///
/// Returns a message when `Resolve::Load` fails, a service has no `Resolution`,
/// serialisation fails, or the store cannot be opened, created, or replaced.
pub fn Fn(Store:&Path, Facts:&Path) -> Result<usize, String> {

	let Facts_ = M!(Resolve::Load(Facts) |> Text)?;

	let mut Records:Vec<(String, Vec<u8>)> =
		Vec::with_capacity(Facts_.Services.len());

	for Each in &Facts_.Services {
		let Resolution = Each.Resolution.as_ref().ok_or_else(|| {
			format!(
				"service `{}` has no Resolution; a record without one is an \
				 assertion",
				Each.ID
			)
		})?;

		let Record = Store::Service::Type {
			Dependents:Each.Dependents,

			Derivation:format!("ingest:{}", Facts.display()),

			Id:Each.ID.clone(),

			Line:None,

			Module:Each.Module.clone(),

			Resolution:Store::Service::Resolution {
				Evidence:Resolution.Evidence.clone(),

				Key:Resolution.Key.clone(),

				Mechanism:Resolution.Mechanism.clone(),

				Module:Resolution.Module.clone(),
			},

			Side:Each.Side.clone(),

			SourceSha256:None,

			Symbol:Each.Symbol.clone(),

			Type:String::new(),
		};

		let Key = Record.Key().to_string();

		let Bytes = M!(serde_json::to_vec(&Record) |> Text)?;

		Records.push((Key, Bytes));
	}

	let Metadata = Record::Metadata::Type {
		Derivation:format!("ingest:{}", Facts.display()),

		Projection:String::from("services"),

		Schema:Store::Service::SCHEMA.to_string(),

		Scope:Scope.to_string(),
	};

	let MetadataBytes = M!(serde_json::to_vec(&Metadata) |> Text)?;

	// Open when the store exists, create it when it does not: `create` would
	// truncate a store that already holds something.
	let Database = M!(Take_Ok_Or(
		Database::Type::Open(Store),

		Each,

		_,

		M!(Database::Type::Fn(Store) |> Text)?
	));

	let MetadataKey = Table::Metadata_For("services");

	// Borrow keys and bytes straight from `Records`: `Replace` writes them
	// before `Records` or `MetadataKey` are dropped, so no second copy is
	// needed.
	let mut Borrowed:Vec<(
		TableDefinition<'static, &'static str, &'static [u8]>,

		&str,

		&[u8],
	)> = Vec::with_capacity(Records.len() + 1);

	for (Key, Bytes) in Records.iter() {
		Borrowed.push((Table::Service, Key.as_str(), Bytes.as_slice()));
	}

	Borrowed.push((
		Table::Metadata,

		MetadataKey.as_str(),

		MetadataBytes.as_slice(),
	));

	// Replace, not append: a service that left the fact must leave the store.
	M!(Database.Replace(&[Table::Service, Table::Metadata], &Borrowed) |> Text)?;

	Ok(Records.len())
}

/// What the store holds: the record count and the keys, sorted.
///
/// # Errors
///
/// Returns a message when the store is absent or cannot be opened or read.
pub fn Show(Store:&Path) -> Result<(usize, Vec<String>), String> {

	M!(Guard(Store.is_file(), format!("store absent: `{}`", Store.display())));

	let Store_ = M!(ReadOnly::Type::Open(Store) |> Text)?;

	let Rows = M!(Store_.Each(Table::Service) |> Text)?;

	let mut Keys:Vec<String> = Rows.into_iter().map(|(Key, _)| Key).collect();

	Keys.sort();

	let Count = Keys.len();

	Ok((Count, Keys))
}
