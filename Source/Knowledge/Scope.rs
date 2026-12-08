//! # Knowledge::Scope: which of the three databases a record belongs to
//!
//! ## What this is
//!
//! The closed set of ownership scopes: the Map Maintain writes, the Plan one
//! Element consumes, and the Export a build returns.
//!
//! ## Why it exists
//!
//! The three databases hold the same record shapes and answer different
//! questions - what is known, what this Element requires, what actually
//! happened - so a scope that could be any string would let a Plan be read as
//! a Map and a receipt be mistaken for a requirement.
//!
//! ## What it refuses
//!
//! - A free-form scope: the set is closed, and adding a fourth is a variant
//!   every `match` answers for.
//! - A synonym: `Map` is the global knowledge, `Plan` the projection, `Export`
//!   the evidence; a second word for any of them would let two scopes claim
//!   one database.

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
