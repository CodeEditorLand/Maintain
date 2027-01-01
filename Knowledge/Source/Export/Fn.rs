//! # Knowledge::Export::Fn: write one receipt into the Export database
//!
//! ## Contract
//!
//! - `Fn(LandRoot, &Record::Receipt::RecordReceipt) -> Type<bool>`: writes a
//!   receipt and its metadata into `Target/Knowledge/Export/IPC.redb` under the
//!   receipt's logical identity, and returns whether the database changed.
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
pub fn Fn(
	LandRoot: &Path,

	Value: &Record::Receipt::RecordReceipt,
) -> ErrorResultType<bool> {
	let Directory = LandRoot.join("Target/Knowledge/Export");

	let Export = Directory.join("IPC.redb");

	let Key = super::super::Identity::Receipt::Fn(
		Profile::IdentityProfile::Declared,
		Value,
	)
	.Text()
	.to_string();

	let Value_JSON = serde_json::to_value(Value).map_err(|Each| {
		RuntimeErrorEnum::Refused(format!("receipt record: {Each}"))
	})?;

	let Bytes = Tabular::Record::Codec::Encode_Value(&Key, &Value_JSON)
		.map_err(|Each| {
			RuntimeErrorEnum::Refused(format!("receipt record: {Each}"))
		})?;

	let Metadata = Record::Metadata::RecordMetadata {
		Derivation: "Codegen::Engine::Contract".to_string(),

		Projection: "IPC".to_string(),

		Schema: Record::Schema::Const.to_string(),

		Scope: Scope::KnowledgeScopeEnum::Export.Text().to_string(),
	};

	let Metadata_JSON = serde_json::to_value(&Metadata).map_err(|Each| {
		RuntimeErrorEnum::Refused(format!("metadata record: {Each}"))
	})?;

	let MetadataBytes = Tabular::Record::Codec::Encode_Value(
		Table::Foundation::Identity::MetadataKey::Const,
		&Metadata_JSON,
	)
	.map_err(|Each| {
		RuntimeErrorEnum::Refused(format!("metadata record: {Each}"))
	})?;

	// The existence check opens a read-only handle. It must be released before
	// the write opens the same file read-write, or redb refuses the second open
	// and no second receipt can ever be written.
	let Changed = match Export.exists() {
		true => {
			let Store = ReadOnly::KnowledgeReadOnly::Open(&Export)?;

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
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use super::super::{Database, ReadOnly, Record, Scope};
