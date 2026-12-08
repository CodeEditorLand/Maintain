//! # Identity::Inventory::Environment: one variable the capture asks for
//!
//! ## What this is
//!
//! One environment name and the class that says who sets it: a Cargo-provided
//! value or one that arrives from outside Cargo.
//!
//! ## Why it exists
//!
//! The inventory has to state both facts at once, because they are read by
//! different consumers for different reasons. The configuration reader asks the
//! lookup for the name; the directive writer decides from the class whether
//! that name is watched. Keeping them in one entry means a name cannot be
//! declared for the reader and forgotten by the writer, and it means the
//! directive list is derived from the same list the reader walks.
//!
//! ## What it refuses
//!
//! - A bare name: a name without its class does not compile, so the writer has
//!   no entry it cannot classify.
//! - A second spelling of the class: the entry holds `Class::Enum`, and no
//!   module re-states it as a string.
//! - A value: this is the declaration, not the read. The value comes from the
//!   caller's lookup, so an inventory never carries a build's environment.

/// One environment name the capture may read, with who sets it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// The name the capture passes to its lookup.
	pub Name:String,

	/// Who sets the value, which decides whether a change is watched.
	pub Class:super::Class::Enum,
}
