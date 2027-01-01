//! # DeriveTrack::Track::Extract::Compare::Accepts: Whether one predicate form accepts a method name.
//!
//! ## Contract
//!
//! - `Fn`: whether one predicate form accepts a method name.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTrack::Track::Extract::Compare`; the parent module owns
//!   the shared contract.

/// Whether one predicate form accepts a method name.
pub fn Fn(Form: &Predicate::ProjectPredicateEnum, Method: &str) -> bool {
	match Form {
		Predicate::ProjectPredicateEnum::Exact(Text) => Text == Method,

		Predicate::ProjectPredicateEnum::Prefix(Text) => {
			Method.starts_with(Text.as_str())
		},

		Predicate::ProjectPredicateEnum::Suffix(Text) => {
			Method.ends_with(Text.as_str())
		},

		Predicate::ProjectPredicateEnum::Other(_) => false,
	}
}

use crate::Track::Project::Predicate;
