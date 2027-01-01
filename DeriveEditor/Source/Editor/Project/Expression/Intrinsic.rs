//! # DeriveEditor::Editor::Project::Expression::Intrinsic: A qualified intrinsic the consumer has a lowering for.
//!
//! ## Contract
//!
//! - `ExpressionIntrinsic`: A qualified intrinsic the consumer has a lowering
//!   for.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Expression`; the parent module
//!   owns the shared contract.

/// A qualified intrinsic the consumer has a lowering for.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpressionIntrinsic {
	/// `Math.max(a, b)`
	Max,

	/// `Math.min(a, b)`
	Min,
}

use serde::{Deserialize, Serialize};
