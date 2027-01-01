//! # DeriveEditor::Editor::Project::Expression::Arithmetic: An arithmetic operation the consumer has a lowering for.
//!
//! ## Contract
//!
//! - `ExpressionArithmetic`: An arithmetic operation the consumer has a
//!   lowering for.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Expression`; the parent module
//!   owns the shared contract.

/// An arithmetic operation the consumer has a lowering for.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpressionArithmetic {
	/// `a + b` over signed or literal operands.
	Add,

	/// `a - b` over signed or literal operands.
	Subtract,

	/// `a * b` over either numeric domain.
	Multiply,

	/// `a + b` over unsigned operands, saturating at the domain edge.
	SaturatingAdd,

	/// `a - b` over unsigned operands, saturating at zero.
	SaturatingSubtract,
}

use serde::{Deserialize, Serialize};
