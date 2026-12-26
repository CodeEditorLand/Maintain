//! # Derive::Diff::Project::Realization: one selectable diff backend
//!
//! ## Contract
//!
//! - `Struct`: one member of the `linesDiffComputers` factory: the selector
//!   `Name` and the producing `Expression` form.
//! - `MUST NOT` claim what a backend computes: only the selector and expression
//!   form are stored (mechanism: type).
//!
//! ## Limits
//!
//! - Does not record a guessed factory body; only the expression's form is
//!   recorded.
//! - Does not evaluate or compare the backend.

/// One selectable realization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// The selector name, as the factory spells it.
	pub Name:String,

	/// The form of the producing expression: `Arrow`, `Call`, `New`, `Other`.
	pub Expression:String,
}

use serde::{Deserialize, Serialize};
