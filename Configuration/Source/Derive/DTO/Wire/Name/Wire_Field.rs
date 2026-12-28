//! # Derive::DTO::Wire::Name::Wire_Field: Apply a serde field rename rule.
//!
//! ## Contract
//!
//! - `Fn`: Apply a serde field rename rule.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Wire::Name`; the parent module owns the shared
//!   contract.

/// Apply a serde field rename rule.
pub(crate) fn Fn(Name:&str, Rule:Option<&str>) -> String {

	match Rule {
		Some("lowercase") => Name.to_ascii_lowercase(),

		Some("UPPERCASE") => Name.to_ascii_uppercase(),

		Some("PascalCase") => Pascal_Field(Name),

		Some("camelCase") => Lower_First(&Pascal_Field(Name)),

		Some("SCREAMING_SNAKE_CASE") => Name.to_ascii_uppercase(),

		Some("kebab-case") => Name.replace('_', "-"),

		Some("SCREAMING-KEBAB-CASE") => {
			Name.replace('_', "-").to_ascii_uppercase()
		},

		_ => Name.to_string(),
	}
}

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

use crate::Derive::DTO::Wire::Name::{
	Lower_First::Fn as Lower_First,
	Pascal_Field::Fn as Pascal_Field,
};
