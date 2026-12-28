//! # Derive::IPC::Project::Cancellation: whether a call carries a token
//!
//! ## Contract
//!
//! - `Cancellation`: whether one call site has a parameter whose type names a
//!   cancellation token (`ExplicitToken`).
//! - `MUST NOT` infer a token from a parameter's name: `Extract` sets
//!   `ExplicitToken` from the parameter type text (mechanism:
//!   `Type.contains("CancellationToken")` in `Extract`).
//!
//! ## Limits
//!
//! - Describes this call site only, not the protocol family.
//! - Does not name the token parameter or describe cancellation semantics.

/// Whether one call site carries a cancellation token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// Whether a parameter's type names a cancellation token.
	pub ExplicitToken:bool,
}

use serde::{Deserialize, Serialize};
