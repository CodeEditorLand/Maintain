//! # Policy::Mode::Display: `impl Display for Enum`
//!
//! ## Contract
//!
//! - `TraitImpl`: `impl Display for Enum`
//!
//! ## Limits
//!
//! - One leaf of `Policy::Mode`; the parent module owns the shared contract.

impl std::fmt::Display for crate::Policy::Mode::Enum {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(match self {
			crate::Policy::Mode::Enum::Defined => "defined",

			crate::Policy::Mode::Enum::Outdated => "outdated",

			crate::Policy::Mode::Enum::Latest => "latest",
		})
	}
}

use super::Enum;
