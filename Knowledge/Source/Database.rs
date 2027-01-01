//! # Knowledge::Database: one file, one writer, read-only readers
//!
//! ## Contract
//!
//! - `Fn::Fn(Path) -> Result::Type<Type>`: creates a database at `Path`.
//! - `Open::Fn(Path) -> Result::Type<Type>`: opens an existing database at
//!   `Path`.
//! - `Write::Fn(&Type, Table, Key, Value) -> Result::Type<()>`: inserts one
//!   record and commits before returning.
//! - `Publish::Fn(&Type, Entries) -> Result::Type<()>`: inserts a record set
//!   and commits once.
//! - `Replace::Fn(&Type, Table, Entries) -> Result::Type<()>`: empties the
//!   named tables and inserts entries in one transaction.
//! - `Read::Fn(&Type, Table, Key) -> Result::Type<Option<Vec<u8>>>`: returns
//!   the bytes, or `None` when the key is absent.
//! - `MUST` commit every write before returning; a failure returns
//!   `Enum::Knowledge`.
//! - `MUST NOT` own a record schema; keys are `&str` and values are `&[u8]`
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Does not serialize or validate records; callers supply canonical bytes.
//! - Does not enforce a process-wide single writer beyond redb's own file
//!   semantics.
//! - Maps every redb failure to `Enum::Knowledge` text, losing the typed cause.
//!
//! Schema index: this file declares its children and owns `KnowledgeDatabase`.

#[path = "Database/Fn.rs"]
pub mod Fn;

#[path = "Database/Open.rs"]
pub mod Open;

#[path = "Database/Publish.rs"]
pub mod Publish;

#[path = "Database/Read.rs"]
pub mod Read;

#[path = "Database/Replace.rs"]
pub mod Replace;

#[path = "Database/Write.rs"]
pub mod Write;

/// One open knowledge database.
pub struct KnowledgeDatabase {

	Inner: redb::Database,
}

/// Canonical Container row for one Type.
pub type TypeContainer = Carrier::Row<TypeKind>;

use crate::Record::Artefact::TypeKind;


impl KnowledgeDatabase {

	/// Wraps this Type row as one canonical Container row.
	pub fn As_Container(&self) -> TypeContainer {
		use crate::Record::Artefact::RecordArtefact;

		TypeContainer::From_Body(
			String::from("KnowledgeType"),

			RecordArtefact {
				Schema: String::from("Knowledge"),
				Element: String::from("Knowledge"),
				Kind: String::from("Database"),
				At: String::from(""),
				Digest: String::from(""),
				Variant: String::from(""),
				Round: 0,
			},
		)
	}
}
