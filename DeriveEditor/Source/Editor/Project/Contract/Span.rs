//! # DeriveEditor::Editor::Project::Contract::Span: One byte range in the source that was parsed.
//!
//! ## Contract
//!
//! - `Struct`: One byte range in the source that was parsed.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract`; the parent module owns
//!   the shared contract.

/// One byte range in the source that was parsed.
///
/// A projection that names a member without saying where it is cannot be
/// audited: the reader has a fact and no way back to the text that produced
/// it. `VSCode-Derivation` requires every fact to carry its warrant, and the
/// span is the part of that warrant the producer can always supply.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// The first byte of the construct.
	pub Start:u32,

	/// One past its last byte.
	pub End:u32,
}

use serde::{Deserialize, Serialize};
