//! # Knowledge::Export::Write: write metadata and receipt into one database
//!
//! ## Contract
//!
//! - `Fn(Export, Key, Bytes, MetadataBytes) -> Type<()>`: writes the metadata
//!   and the receipt into one database.
//!
//! ## Limits
//!
//! - Creates the parent directory when absent; propagates database errors.

/// Write the metadata and the receipt into one database.
pub(in crate::Export) fn Fn(
	Export:&Path,

	Key:&str,

	Bytes:&[u8],

	MetadataBytes:&[u8],
) -> ErrorResultType<()> {

	match Export.parent() {
		Some(Directory) => {
			std::fs::create_dir_all(Directory).map_err(RuntimeErrorEnum::IO)?;
		},

		None => {},
	}

	Database::KnowledgeDatabase::Fn(Export)?.Publish(&[
		(
			Table::Foundation::Identity::Metadata::Const,

			Table::Foundation::Identity::MetadataKey::Const,

			MetadataBytes,
		),

		(Table::Structure::Record::Receipt::Const, Key, Bytes),
	])?;

	Ok(())
}

use std::path::Path;

use Tabular::Storage::Table;

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};

use crate::Database;
