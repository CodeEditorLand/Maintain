//! # DeriveEditor::Editor::Project::Contract::SourceIdentity: The identity of the source text one projection was derived from.
//!
//! ## Contract
//!
//! - `Struct`: The identity of the source text one projection was derived from.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract`; the parent module owns
//!   the shared contract.

/// The identity of the source text one projection was derived from.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Struct {
	/// Repository-relative path, so a reader can go and look.
	pub Path:String,

	/// The upstream revision the text was read at.
	pub Revision:String,

	/// Hex SHA-256 of the exact bytes that were parsed.
	pub Fingerprint:String,

	/// How many bytes those were.
	pub Bytes:usize,

	/// The language the parser was told to expect.
	pub Language:String,

	/// The other modules this projection also carries.
	///
	/// A selected type may name a type from another module - `Range` names
	/// `Position` - and a consumer cannot emit a struct whose field type it
	/// has never seen. Each dependency is recorded with its own path,
	/// revision and fingerprint, so the projection's provenance is the set
	/// of bytes it was built from, not just the primary file.
	#[serde(default)]
	pub Dependency:Vec<Struct>,
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
