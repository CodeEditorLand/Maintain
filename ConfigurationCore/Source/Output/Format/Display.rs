//! # ConfigurationCore::Output::Format::Display: `impl Display for Enum`
//!
//! ## Contract
//!
//! - `TraitImpl`: `impl Display for Enum`
//!
//! ## Limits
//!
//! - One leaf of `ConfigurationCore::Output::Format`; the parent module owns the
//!   shared contract.

impl std::fmt::Display for crate::Output::Format::Enum {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			crate::Output::Format::Enum::Table => {
				write!(Formatter, "table")
			},

			crate::Output::Format::Enum::JSON => {
				write!(Formatter, "json")
			},

			crate::Output::Format::Enum::Environment => {
				write!(Formatter, "env")
			},
		}
	}
}

use super::Enum;
