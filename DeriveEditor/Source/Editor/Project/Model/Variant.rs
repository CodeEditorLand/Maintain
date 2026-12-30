//! # DeriveEditor::Editor::Project::Model::Variant: One enum variant.
//!
//! ## Contract
//!
//! - `Struct`: One enum variant.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Model`; the parent module owns the
//!   shared contract.

/// One enum variant.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Struct {
	/// The variant name.
	pub Name:String,

	/// The discriminant the source states, in the source's own numbering.
	///
	/// Kept as written rather than renumbered from zero: `MarkerSeverity`
	/// declares 1, 2, 4 and 8, and those numbers cross a wire. Compacting them
	/// would change what every existing message means.
	///
	/// A string enum has no discriminant, so this is zero and `Text` carries
	/// the value the source states instead.
	#[serde(default)]
	pub Value:i64,

	/// The text, when the source states a string value.
	#[serde(default)]
	pub Text:Option<String>,
}

use serde::{Deserialize, Serialize};
