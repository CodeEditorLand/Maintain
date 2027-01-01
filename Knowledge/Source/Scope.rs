//! # Knowledge::Scope: which of the three databases a record belongs to
//!
//! ## Contract
//!
//! - `KnowledgeScopeEnum`: the closed set of ownership scopes: `Map`, `Plan`,
//!   `Export`.
//! - `Text::Fn(&Enum) -> &'static str`: the word the database names for the
//!   scope.
//! - `MUST` stay a closed enum: adding a fourth scope is a variant every
//!   `match` answers for (mechanism: `match`).
//! - Refuses a free-form scope string (mechanism: enum type).
//!
//! ## Limits
//!
//! - Does not map a scope to a database path; callers use `Text::Fn` and the
//!   scope's own store.
//!
//! Because: the three databases hold the same record shapes and answer
//! different questions.
//!
//! Schema index: this file declares its children and owns `KnowledgeScopeEnum`.

#[path = "Scope/Text.rs"]
pub mod Text;

/// One ownership scope of a knowledge database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KnowledgeScopeEnum {
	/// The global knowledge Maintain owns.
	Map,

	/// The immutable projection one Element consumes.
	Plan,

	/// The evidence one build returns.
	Export,
}
