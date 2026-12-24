//! # Derive::Editor::Project::Expression::Intrinsic: A qualified intrinsic the consumer has a lowering for.
//!
//! ## Contract
//!
//! - `Enum`: A qualified intrinsic the consumer has a lowering for.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Project::Expression`; the parent module owns the shared contract.

use serde::{Deserialize, Serialize};

/// A qualified intrinsic the consumer has a lowering for.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// `Math.max(a, b)`
	Max,

	/// `Math.min(a, b)`
	Min,
}
