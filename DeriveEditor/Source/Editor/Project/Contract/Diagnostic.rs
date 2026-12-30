//! # DeriveEditor::Editor::Project::Contract::Diagnostic: What the producer managed to do with one module.
//!
//! ## Contract
//!
//! - `Struct`: What the producer managed to do with one module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract`; the parent module owns
//!   the shared contract.

/// What the producer managed to do with one module.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Struct {
	/// How many symbols the producer saw (fields, operations, variants or
	/// one service).
	pub Symbol:usize,

	/// How many symbols were supported (lowered operations, variants or the
	/// service).
	pub Supported:usize,

	/// How many operations were refused; their reasons are in `Note`.
	pub Unsupported:usize,

	/// Everything a reader needs to judge the projection, in order.
	pub Note:Vec<String>,
}

use serde::{Deserialize, Serialize};
