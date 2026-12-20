//! # Knowledge::Export: what a generation actually produced, stored
//!
//! ## Contract
//!
//! - `Fn(LandRoot, &Record::Receipt::Type) -> Type<bool>`: writes a receipt and
//!   its metadata into `Target/Knowledge/Export/IPC.redb` under the receipt's
//!   logical identity, and returns whether the database changed.
//! - `MUST` write the metadata and receipt in one transaction through
//!   `Database::Publish`.
//! - `MUST` return `false` without writing when the same receipt bytes already
//!   exist under its key.
//! - Refuses a receipt or metadata record that cannot be serialised (mechanism:
//!   `Result` with `Enum::Refused`), and database or read errors (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not verify the artifact bytes the receipt names; it stores the
//!   receipt as given.
//! - Does not remove stale receipts or reconcile against a Plan.
//! - Metadata is fixed to derivation `Codegen::Contract` and projection `IPC`.
//!
//! Implementation detail: `Write` is used by `Fn` alone.

use std::path::Path;

use Tabular::Table;

use super::{Database, ReadOnly, Record, Scope};

use crate::{
	Identity::Profile,
	Runtime::Error::{Enum, Result::Type},
};

/// Write one receipt into the Export database.
///
/// Returns whether the database changed.
///
/// # Errors
///
/// Returns `Enum::Refused` when the receipt or metadata cannot be serialised,
/// and propagates database open, read and write errors.
pub fn Fn(LandRoot:&Path, Value:&Record::Receipt::Type) -> Type<bool> {

	let Directory = LandRoot.join("Target/Knowledge/Export");

	let Export = Directory.join("IPC.redb");

	let Bytes = serde_json::to_vec(Value)
		.map_err(|Each| Enum::Refused(format!("receipt record: {Each}")))?;

	let Key = super::Identity::Receipt(Profile::Enum::Declared, Value)
		.Text()
		.to_string();

	let Metadata = Record::Metadata::Type {
		Derivation:"Codegen::Contract".to_string(),

		Projection:"IPC".to_string(),

		Schema:Record::Schema.to_string(),

		Scope:Scope::Enum::Export.Text().to_string(),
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
