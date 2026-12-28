//! # Derive::Track::Extract::Compare::Accepts: Whether one predicate form accepts a method name.
//!
//! ## Contract
//!
//! - `Fn`: whether one predicate form accepts a method name.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Track::Extract::Compare`; the parent module owns the
//!   shared contract.

/// Whether one predicate form accepts a method name.
pub(crate) fn Fn(Form:&Predicate::Enum, Method:&str) -> bool {

	match Form {
		Predicate::Enum::Exact(Text) => Text == Method,

		Predicate::Enum::Prefix(Text) => Method.starts_with(Text.as_str()),

		Predicate::Enum::Suffix(Text) => Method.ends_with(Text.as_str()),

		Predicate::Enum::Other(_) => false,
	}
}

use crate::Derive::Track::Project::Predicate;
