//! # Knowledge::Reader: a Plan that states what it is, or a refusal
//!
//! ## Contract
//!
//! - `Fn::Fn(Path, Scope::KnowledgeScopeEnum) -> Result::Type<Type>`: opens a
//!   database read-only, reads and decodes its metadata record, checks its
//!   schema and scope, and returns a handle only when both match.
//! - `Metadata::Fn(&Type) -> &Metadata::RecordMetadata`: returns the metadata
//!   the database was opened with.
//! - `Each::Fn(&Type, Table) -> Result::Type<Vec<(String, Vec<u8>)>>` and
//!   `Read::Fn(&Type, Table, Key) -> Result::Type<Option<Vec<u8>>>`: read
//!   through the read-only handle.
//! - Refuses a missing metadata record, a metadata record that does not decode,
//!   a schema mismatch, or a scope mismatch (mechanism: `Result` returns
//!   `Enum::Knowledge`).
//!
//! ## Limits
//!
//! - Does not validate records in tables beyond the metadata check.
//! - Has no write method; the handle is read-only
//!   (`ReadOnly::KnowledgeReadOnly`).
//!
//! Schema index: this file declares its children and owns `KnowledgeReader`.

#[path = "Reader/Each.rs"]
pub mod Each;

#[path = "Reader/Fn.rs"]
pub mod Fn;

#[path = "Reader/Metadata.rs"]
pub mod Metadata;

#[path = "Reader/Read.rs"]
pub mod Read;

/// One opened database, with the metadata that names it.
pub struct KnowledgeReader {
	Store: ReadOnly::KnowledgeReadOnly,

	Metadata: Record::Metadata::RecordMetadata,
}

use crate::{ReadOnly, Record};
