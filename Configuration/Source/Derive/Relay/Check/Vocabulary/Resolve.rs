//! # Derive::Relay::Check::Vocabulary::Resolve: Resolve one wire method name to its matching vocabulary evidence.
//!
//! ## Contract
//!
//! - `Method `Resolve``: Resolve one wire method name to its matching vocabulary evidence.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Check::Vocabulary`; the parent module owns the shared contract.

use crate::Derive::Relay::Check::Vocabulary::Struct;

impl Struct {
	/// Resolve one wire method name to its matching vocabulary evidence.
	pub fn Resolve(&self, Wire:&str) -> Option<String> {
		if self.Channel.contains(Wire) {
			return Some(format!("Channel:{Wire}"));
		}

		for Each in &self.Claims {
			let Matched = match Each.Kind.as_str() {
				"Exact" => Wire == Each.Pattern.as_str(),

				"Prefix" => Wire.starts_with(Each.Pattern.as_str()),

				"Suffix" => Wire.ends_with(Each.Pattern.as_str()),

				_ => false,
			};

			if Matched {
				return Some(format!(
					"Claim:{}:{}:{}",
					Each.Domain, Each.Pattern, Each.Kind
				));
			}
		}

		if self.Routes.contains(Wire) {
			return Some(format!("Route:{Wire}"));
		}

		None
	}
}
