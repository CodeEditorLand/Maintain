//! # Derive::IPC::Project::Cancellation: whether the call site carries a token
//!
//! ## What this is
//!
//! One fact: whether any parameter of the operation is a cancellation token.
//!
//! ## Why it exists
//!
//! Cancellation semantics differ per transport, and a consumer that assumes a
//! token exists where the source has none invents an obligation. Recording the
//! call site's own shape keeps that difference visible.
//!
//! ## What it refuses
//!
//! - An inherited assumption: the fact describes this call site, not the
//!   protocol family.
//! - A token by name similarity alone: the parameter's type is what is read.

use serde::{Deserialize, Serialize};

/// Whether one call site carries a cancellation token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cancellation {
	/// Whether a parameter's type names a cancellation token.
	pub ExplicitToken:bool,
}
