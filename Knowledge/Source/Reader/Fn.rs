//! # Knowledge::Reader::Fn: open a database read-only and validate its metadata
//!
//! ## Contract
//!
//! - `Fn(Path, Scope::KnowledgeScopeEnum) -> Result::Type<Type>`: opens a
//!   database read-only, reads and decodes its metadata record, checks its
//!   schema and scope, and returns a handle only when both match.
//! - Refuses a missing metadata record, a metadata record that does not decode,
//!   a schema mismatch, or a scope mismatch (mechanism: `Result` returns
//!   `Enum::Knowledge`).
//!
//! ## Limits
//!
//! - Does not validate records in tables beyond the metadata check.

/// Open a database read-only and validate its metadata.
///
/// # Errors
///
/// Returns `Enum::Knowledge` when the database cannot be opened, the metadata
/// record is absent or does not decode, or its schema or scope differs from the
/// requested one.
pub fn Fn(
	Path: &Path,

	Scope: Scope::KnowledgeScopeEnum,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<KnowledgeReader> {
	let Store = ReadOnly::KnowledgeReadOnly::Open(Path)?;

	let Bytes = M!(Take_Some_Or(
		Store.Read(
			Table::Foundation::Identity::Metadata::Const,
			Table::Foundation::Identity::MetadataKey::Const
		)?,
		Each,
		{
			return Err(RuntimeErrorEnum::Knowledge(format!(
				"{}: no metadata record; the file cannot state its schema or \
				 scope",
				Path.display()
			)));
		}
	));

	let Value = M!(Take_Ok(
		Tabular::Record::Codec::Decode_Value(&Bytes),
		Each,
		Each,
		{
			return Err(RuntimeErrorEnum::Knowledge(format!(
				"{}: metadata does not decode: {Each}",
				Path.display()
			)));
		}
	));

	let Metadata: Metadata::RecordMetadata =
		M!(Take_Ok(serde_json::from_value(Value), Each, Each, {
			return Err(RuntimeErrorEnum::Knowledge(format!(
				"{}: metadata does not decode: {Each}",
				Path.display()
			)));
		}));

	match Metadata.Schema == Schema::Const {
		true => {},

		false => {
			return Err(RuntimeErrorEnum::Knowledge(format!(
				"{}: schema `{}` is not `{}`",
				Path.display(),
				Metadata.Schema,
				Schema::Const
			)));
		},
	}

	match Metadata.Scope == Scope.Text() {
		true => {},

		false => {
			return Err(RuntimeErrorEnum::Knowledge(format!(
				"{}: scope `{}` was opened as `{}`",
				Path.display(),
				Metadata.Scope,
				Scope.Text()
			)));
		},
	}

	use ::Generator::Runtime::Error::RuntimeErrorEnum;

	Ok(KnowledgeReader { Metadata, Store })
}

use std::path::Path;

use Tabular::Storage::Table;

use crate::{
	ReadOnly,
	Record::{Metadata, Schema},
	Scope,
};
use super::KnowledgeReader;
