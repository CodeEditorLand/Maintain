//! # Derive::Editor::Project::Expression::Logic: A boolean connective the consumer has a lowering for.
//!
//! ## Contract
//!
//! - `Enum`: A boolean connective the consumer has a lowering for.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Project::Expression`; the parent module owns the shared contract.

use serde::{Deserialize, Serialize};

/// A boolean connective the consumer has a lowering for.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// `a && b`
	And,

	/// `a || b`
	Or,
}
