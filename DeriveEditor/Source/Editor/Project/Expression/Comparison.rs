//! # DeriveEditor::Editor::Project::Expression::Comparison: A comparison the consumer has a lowering for.
//!
//! ## Contract
//!
//! - `ExpressionComparison`: A comparison the consumer has a lowering for.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Expression`; the parent module owns
//!   the shared contract.

/// A comparison the consumer has a lowering for.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpressionComparison {

	/// `a < b`
	LessThan,

	/// `a <= b`
	LessThanOrEqual,

	/// `a > b`
	GreaterThan,

	/// `a >= b`
	GreaterThanOrEqual,

	/// `a === b`
	StrictEqual,

	/// `a !== b`
	StrictNotEqual,

	/// `a == b`
	Equal,

	/// `a != b`
	NotEqual,
}

use serde::{Deserialize, Serialize};
