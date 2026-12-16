//! # Knowledge::Ingest: put a fact into the store, durably
//!
//! ## What this is
//!
//! Reads a services fact and writes one `Service` record per service into the
//! knowledge store, replacing the table so a record that disappeared from the
//! fact disappears from the store.
//!
//! ## Why it exists
//!
//! A fact in `Target/` is one `rm` away from gone. The store gives the same
//! fact a stable address that every verb can open without a flag, so a query
//! does not have to be re-run to be asked again.
//!
//! ## What it refuses
//!
//! - A service without `Resolution`: a record whose key cannot name the
//!   mechanism resolving it is an assertion, and an assertion cannot adapt.
//! - An unknown fact schema: `Resolve::Load` checks it, and this module does
//!   not guess a shape it was not promised.
//! - A partial write: the metadata record and the rows are replaced in one
//!   transaction, so a store never describes a fact it does not hold.

use std::path::Path;

use redb::TableDefinition;
use Store::Table;

use crate::{
	Knowledge::{Database, ReadOnly, Record},
	Resolve,
};

/// The scope a store written by this verb declares.
pub const SCOPE:&str = "global";

/// Ingest a fact, replacing the service table. Returns how many records were
/// written.
pub fn Fn(Store:&Path, Facts:&Path) -> Result<usize, String> {
	let Facts_ = (Resolve::Load(Facts)).map_err(|Each| format!("{Each}"))?;

	let mut Records:Vec<(String, Vec<u8>)> =
		Vec::with_capacity(Facts_.Services.len());

	for Each in &Facts_.Services {
		let Resolution = Each.Resolution.as_ref().ok_or_else(|| {
			format!(
				"service `{}` has no Resolution; a record without one is an \
				 assertion",
				Each.Id
			)
		})?;

		let Record = Store::Service::Type {
			Id:Each.Id.clone(),

			Symbol:Each.Symbol.clone(),

			Module:Each.Module.clone(),

			Side:Each.Side.clone(),

			Dependents:Each.Dependents,

			Line:None,

			SourceSha256:None,

			Resolution:Store::Service::Resolution {
				Mechanism:Resolution.Mechanism.clone(),

				Module:Resolution.Module.clone(),

				Key:Resolution.Key.clone(),

				Evidence:Resolution.Evidence.clone(),
			},

			Derivation:format!("ingest:{}", Facts.display()),
		};

		let Key = Record.Key().to_string();

		let Bytes =
			(serde_json::to_vec(&Record)).map_err(|Each| format!("{Each}"))?;

		Records.push((Key, Bytes));
	}

	let Metadata = Record::Metadata::Type {
		Schema:Store::Service::SCHEMA.to_string(),

		Scope:SCOPE.to_string(),

		Derivation:format!("ingest:{}", Facts.display()),

		Projection:String::from("services"),
	};

	let MetadataBytes =
		(serde_json::to_vec(&Metadata)).map_err(|Each| format!("{Each}"))?;

	// Open when the store exists, create it when it does not: `create` would
	// truncate a store that already holds something.
	let Database = match Database::Type::Open(Store) {
		Ok(Each) => Each,

		Err(_) => {
			(Database::Type::Fn(Store)).map_err(|Each| format!("{Each}"))?
		},
	};

	let mut Entries:Vec<(
		TableDefinition<'static, &'static str, &'static [u8]>,
		String,
		Vec<u8>,
	)> = Vec::with_capacity(Records.len() + 1);

	for (Key, Bytes) in Records.iter() {
		Entries.push((Table::Service, Key.clone(), Bytes.clone()));
	}

	Entries.push((
		Table::Metadata,
		Table::Metadata_For("services"),
		MetadataBytes,
	));

	let Borrowed:Vec<_> = Entries
		.iter()
		.map(|(At, Key, Bytes)| (*At, Key.as_str(), Bytes.as_slice()))
		.collect();

	// Replace, not append: a service that left the fact must leave the store.
	(Database.Replace(&[Table::Service, Table::Metadata], &Borrowed))
		.map_err(|Each| format!("{Each}"))?;

	Ok(Records.len())
}

/// What the store holds: the record count and the keys, sorted.
pub fn Show(Store:&Path) -> Result<(usize, Vec<String>), String> {
	if !Store.is_file() {
		return Err(format!("store absent: `{}`", Store.display()));
	}

	let Store_ =
		(ReadOnly::Type::Open(Store)).map_err(|Each| format!("{Each}"))?;

	let Rows =
		(Store_.Each(Table::Service)).map_err(|Each| format!("{Each}"))?;

	let mut Keys:Vec<String> = Rows.into_iter().map(|(Key, _)| Key).collect();

	Keys.sort();

	let Count = Keys.len();

	Ok((Count, Keys))
}
