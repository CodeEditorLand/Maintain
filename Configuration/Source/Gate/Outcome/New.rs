//! # Gate::Outcome::New: Build one outcome from a result.
//!
//! ## Contract
//!
//! - `Method`: Build one outcome from a result.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Outcome`; the parent module owns the shared contract.

impl GateOutcomeRow {
	/// Build one outcome from a result.
	pub fn New(Name: &str, Result: Result<(), String>) -> Self {
		match Result {
			Ok(()) => {
				Self {
					Detail: String::from("ok"),

					Name: Name.to_string(),

					Passed: true,
				}
			},

			Err(Why) => {
				Self { Detail: Why, Name: Name.to_string(), Passed: false }
			},
		}
	}
}

use super::GateOutcomeRow;
