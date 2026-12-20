//! # Knowledge::Scope: which of the three databases a record belongs to
//!
//! ## Contract
//!
//! - `Enum`: the closed set of ownership scopes: `Map`, `Plan`, `Export`.
//! - `Enum::Text(&self) -> &'static str`: the word the database names for the
//!   scope.
//! - `MUST` stay a closed enum: adding a fourth scope is a variant every
//!   `match` answers for (mechanism: `match`).
//! - Refuses a free-form scope string (mechanism: enum type).
//!
//! ## Limits
//!
//! - Does not map a scope to a database path; callers use `Text` and the
//!   scope's own store.
//!
//! Because: the three databases hold the same record shapes and answer
//! different questions.

/// One ownership scope of a knowledge database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enum {

	/// The global knowledge Maintain owns.
	Map,

	/// The immutable projection one Element consumes.
	Plan,

	/// The evidence one build returns.
	Export,
}

impl Enum {

	/// The word the database names for this scope.
	pub fn Text(&self) -> &'static str {
		match self {
			Enum::Map => "Map",

			Enum::Plan => "Plan",

			Enum::Export => "Export",
		}
	}
}
