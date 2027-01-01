//! # Knowledge::Scope::Text: the word the database names for a scope
//!
//! ## Contract
//!
//! - `Fn(&Enum) -> &'static str`: the word the database names for the scope.
//!
//! ## Limits
//!
//! - Maps only the three closed scope variants.

impl KnowledgeScopeEnum {

	/// The word the database names for this scope.
	pub fn Text(&self) -> &'static str {
		match self {
			KnowledgeScopeEnum::Map => "Map",

			KnowledgeScopeEnum::Plan => "Plan",

			KnowledgeScopeEnum::Export => "Export",
		}
	}
}

use super::KnowledgeScopeEnum;
