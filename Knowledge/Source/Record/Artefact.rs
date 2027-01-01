//! # Knowledge::Record::Artefact: what an Element actually produced
//!
//! ## Contract
//!
//! - `RecordArtefact`: one record per artefact an Element publishes: element,
//!   kind, tree-relative address, digest, variant and round.
//! - `Key::Fn(&Type) -> String`: the store key `Element/Kind`.
//! - `Schema::Const`: the record schema this module writes.
//! - `MUST` carry the digest of the bytes at `At`, so a consumer can detect
//!   stale bytes.
//! - `MUST` carry the tree-relative address in `At`.
//!
//! ## Limits
//!
//! - Does not reject an empty `Digest` or `At`; emptiness is not validated
//!   here.
//! - Does not check that the bytes under `At` still match `Digest`.
//!
//! Because: an address plus a digest lets a consumer ask for what shipped
//! instead of guessing a directory path.
//!
//! Schema index: this file declares its children and owns `RecordArtefact`.

#[path = "Artefact/ImplCanonicalSealed.rs"]
pub mod ImplCanonicalSealed;

#[path = "Artefact/ImplCanonicalValue.rs"]
pub mod ImplCanonicalValue;

#[path = "Artefact/Key.rs"]
pub mod Key;

#[path = "Artefact/Schema.rs"]
pub mod Schema;

/// One artefact, as its producer declared it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordArtefact {
	/// The record schema this module writes.
	pub Schema: String,

	/// The Element that produced it, e.g. `Rest`.
	pub Element: String,

	/// What it is: `Tree`, `Pages`, `File`, `Sidecar`.
	pub Kind: String,

	/// The tree-relative address, e.g. `Element/Rest/Target/Microsoft/VSCode`.
	pub At: String,

	/// The digest of everything under `At`, so a consumer can refuse stale
	/// bytes.
	pub Digest: String,

	/// Which product it belongs to, or empty when it belongs to all of them.
	pub Variant: String,

	/// The round that published it.
	pub Round: u64,
}

/// Validates one Type row: Schema is required.
pub fn Validate_Type(Body: &RecordArtefact) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from("KnowledgeType: Schema is required"));
	}

	Ok(())
}

// Canonical KnowledgeType Container kind (`Body = Type`).
Carrier::Define_Container_Kind!(
	TypeKind,
	"KnowledgeType",
	RecordArtefact,
	Columns = ["Schema", "Element", "Kind", "At", "Digest", "Variant", "Round"],
	Validate = Validate_Type
);

/// Canonical Container row for one Type.
pub type TypeContainer = Carrier::Row<TypeKind>;

impl RecordArtefact {
	/// Wraps this Type row as one canonical Container row.
	pub fn As_Container(&self) -> TypeContainer {
		TypeContainer::From_Body(
			format!("KnowledgeType:{}", self.Schema),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
