//! # Derive::DTO::Wire::Name::Wire_Variant: Apply a serde variant rename rule.
//!
//! ## Contract
//!
//! - `Fn`: Apply a serde variant rename rule.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Wire::Name`; the parent module owns the shared contract.

use syn::{
	Attribute,
	Fields,
	GenericArgument,
	Item,
	Lit,
	LitStr,
	PathArguments,
	Type,
	parse::Parser as _,
};

use crate::Derive::DTO::Wire::Name::Snake_Variant::Fn as Snake_Variant;

use crate::Derive::DTO::Wire::Name::Lower_First::Fn as Lower_First;

/// Apply a serde variant rename rule.
pub(crate) fn Fn(Name:&str, Rule:Option<&str>) -> String {
	match Rule {
		Some("lowercase") => Name.to_ascii_lowercase(),

		Some("UPPERCASE") => Name.to_ascii_uppercase(),

		Some("camelCase") => Lower_First(Name),

		Some("snake_case") => Snake_Variant(Name),

		Some("SCREAMING_SNAKE_CASE") => {
			Snake_Variant(Name).to_ascii_uppercase()
		},

		Some("kebab-case") => Snake_Variant(Name).replace('_', "-"),

		Some("SCREAMING-KEBAB-CASE") => {
			Snake_Variant(Name).replace('_', "-").to_ascii_uppercase()
		},

		_ => Name.to_string(),
	}
}
