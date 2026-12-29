//! # Knowledge::Export::Fn: write one receipt into the Export database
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

	let Key =
		super::super::Identity::Receipt::Fn(Profile::Enum::Declared, Value)
			.Text()
			.to_string();

	let Metadata = Record::Metadata::Type {
		Derivation:"Codegen::Engine::Contract".to_string(),

		Projection:"IPC".to_string(),

		Schema:Record::Schema::Const.to_string(),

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

			let Changed = match Store
				.Read(Table::Structure::Record::Receipt::Const, &Key)?
			{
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
			super::Write::Fn(&Export, &Key, &Bytes, &MetadataBytes)?;

			Ok(true)
		},

		false => Ok(false),
	}
}

use std::path::Path;

use Tabular::Storage::Table;
use Identity::Profile;

use super::super::{Database, ReadOnly, Record, Scope};
use ::Generator::Runtime::Error::{Enum, Result::Type};
