//! # Knowledge::Export: what a generation actually produced, stored
//!
//! ## What this is
//!
//! The evidence database: a receipt is written under its own logical identity,
//! next to the metadata record that says the file is an Export.
//!
//! ## Why it exists
//!
//! The Map is what Maintain knows, a Plan is what one Element requires, and an
//! Export is what a run actually did. Keeping the three in separate files means
//! a consumer cannot rewrite its own input, and a reconciliation can compare an
//! Export against the Plan it was produced from without either file being
//! authoritative for the other.
//!
//! ## What it refuses
//!
//! - A shared file: the Export is its own database, never the Plan.
//! - A rewritten receipt: an attempt's identity is the receipt's content, so a
//!   different result is a different record rather than an edit.
//! - A silent replay: an identical receipt is reported unchanged, not written
//!   again.

use std::path::Path;

use Knowledge::Table;

use super::{Database, ReadOnly, Record, Scope};
use crate::{
	Identity::Profile,
	Runtime::Error::{Enum, Result::Type},
};

/// Write one receipt into the Export database.
///
/// Returns whether the database changed.
pub fn Fn(LandRoot:&Path, Value:&Record::Receipt::Type) -> Type<bool> {
	let Directory = LandRoot.join("Target/Knowledge/Export");

	let Export = Directory.join("IPC.redb");

	let Bytes = serde_json::to_vec(Value)
		.map_err(|Each| Enum::Refused(format!("receipt record: {Each}")))?;

	let Key = super::Identity::Receipt(Profile::Enum::Declared, Value)
		.Text()
		.to_string();

	let Metadata = Record::Metadata::Type {
		Schema:Record::SCHEMA.to_string(),

		Scope:Scope::Enum::Export.Text().to_string(),

		Derivation:"Codegen::Contract".to_string(),

		Projection:"IPC".to_string(),
	};

	let MetadataBytes = serde_json::to_vec(&Metadata)
		.map_err(|Each| Enum::Refused(format!("metadata record: {Each}")))?;

	// The existence check opens a read-only handle. It must be released before
	// the write opens the same file read-write, or redb refuses the second open
	// and no second receipt can ever be written.
	let Changed = match Export.exists() {
		true => {
			let Store = ReadOnly::Type::Open(&Export)?;

			let Changed = match Store.Read(Table::Receipt, &Key)? {
				Some(Each) => Each != Bytes,

				None => true,
			};

			drop(Store);

			Changed
		},

		false => true,
	};

	match Changed {
		true => {
			Write(&Export, &Key, &Bytes, &MetadataBytes)?;

			Ok(true)
		},

		false => Ok(false),
	}
}

/// Write the metadata and the receipt into one database.
fn Write(Export:&Path, Key:&str, Bytes:&[u8], MetadataBytes:&[u8]) -> Type<()> {
	match Export.parent() {
		Some(Directory) => {
			std::fs::create_dir_all(Directory).map_err(Enum::IO)?;
		},

		None => {},
	}

	let Store = Database::Type::Fn(Export)?;

	Store.Publish(&[
		(Table::Metadata, Table::MetadataKey, MetadataBytes),
		(Table::Receipt, Key, Bytes),
	])?;

	Ok(())
}
