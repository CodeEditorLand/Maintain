//! # Derive::Track::Extract::Form::Patterns: The string literals one pattern names.
//!
//! ## Contract
//!
//! - `Fn`: the string literals one pattern names.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Track::Extract::Form`; the parent module owns the
//!   shared contract.

/// The string literals one pattern names.
pub(crate) fn Fn(Pattern:&Pat) -> Vec<String> {

	match Pattern {
		Pat::Lit(Each) => {
			match &Each.lit {
				Lit::Str(Value) => vec![Value.value()],

				_ => Vec::new(),
			}
		},

		Pat::Or(Each) => Each.cases.iter().flat_map(Fn).collect(),

		Pat::Paren(Each) => Fn(&Each.pat),

		_ => Vec::new(),
	}
}

use syn::{Lit, Pat};
