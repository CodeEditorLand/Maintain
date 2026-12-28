//! # Knowledge::Scope::Text: the word the database names for a scope
//!
//! ## Contract
//!
//! - `Fn(&Enum) -> &'static str`: the word the database names for the scope.
//!
//! ## Limits
//!
//! - Maps only the three closed scope variants.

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

use super::Enum;
