//! # Knowledge::ReadOnly: one file, opened without the right to write
//!
//! ## Contract
//!
//! - `Open::Fn(Path) -> Result::Type<Type>`: opens an existing database
//!   read-only with integrity checking enabled on open.
//! - `Each::Fn(&Type, Table) -> Result::Type<Vec<(String, Vec<u8>)>>`: reads
//!   every key and bytes in a table.
//! - `Read::Fn(&Type, Table, Key) -> Result::Type<Option<Vec<u8>>>`: returns
//!   one record's bytes, or `None` when absent.
//! - `MUST NOT` expose any write or commit method (mechanism: type has only
//!   read methods).
//! - Refuses a missing or corrupt file when `open_read_only` fails (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not validate a record schema or metadata; `Reader::Fn` owns that
//!   check.
//! - Maps every redb failure to `Enum::Knowledge` text, losing the typed cause.
//!
//! Schema index: this file declares its children and owns `KnowledgeReadOnly`.

#[path = "ReadOnly/Each.rs"]
pub mod Each;

#[path = "ReadOnly/Open.rs"]
pub mod Open;

#[path = "ReadOnly/Read.rs"]
pub mod Read;

/// One open knowledge database, without the right to write.
pub struct KnowledgeReadOnly {

	Inner: redb::ReadOnlyDatabase,
}

/// Canonical Container row for one Type.
pub type TypeContainer = Carrier::Row<TypeKind>;

use crate::Record::Artefact::TypeKind;


impl KnowledgeReadOnly {

	/// Wraps this Type row as one canonical Container row.
	pub fn As_Container(&self) -> TypeContainer {
		use crate::Record::Artefact::RecordArtefact;

		TypeContainer::From_Body(
			String::from("KnowledgeType"),

			RecordArtefact {
				Schema: String::from("Knowledge"),
				Element: String::from("Knowledge"),
				Kind: String::from("ReadOnly"),
				At: String::from(""),
				Digest: String::from(""),
				Variant: String::from(""),
				Round: 0,
			},
		)
	}
}
