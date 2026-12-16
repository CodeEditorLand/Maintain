//! # Derive::Diff::Project::Realization: one selectable diff backend
//!
//! ## What this is
//!
//! A member of upstream's `linesDiffComputers` factory: the selector name and
//! the expression form that produces it.
//!
//! ## Why it exists
//!
//! Microsoft already publishes four diff realizations behind one factory. That
//! is the realization-selection pattern Land wants, in shipping code - so it is
//! read as data rather than redesigned.
//!
//! ## What it refuses
//!
//! - A behavioural claim: the record says which backends are selectable, not
//!   what each computes.
//! - A guessed factory body: only the expression's form is recorded.

use serde::{Deserialize, Serialize};

/// One selectable realization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The selector name, as the factory spells it.
	pub Name:String,

	/// The form of the producing expression: `Arrow`, `Call`, `New`, `Other`.
	pub Expression:String,
}
