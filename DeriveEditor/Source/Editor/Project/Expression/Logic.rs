//! # DeriveEditor::Editor::Project::Expression::Logic: A boolean connective the consumer has a lowering for.
//!
//! ## Contract
//!
//! - `ExpressionLogic`: A boolean connective the consumer has a lowering for.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Expression`; the parent module owns
//!   the shared contract.

/// A boolean connective the consumer has a lowering for.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpressionLogic {

	/// `a && b`
	And,

	/// `a || b`
	Or,
}

use serde::{Deserialize, Serialize};
