//! # Policy::Scope::Discover::Clean: A policy root with its `./` prefix and trailing slashes removed.
//!
//! ## Contract
//!
//! - `Fn`: A policy root with its `./` prefix and trailing slashes removed.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover`; the parent module owns the shared
//!   contract.

/// A policy root with its `./` prefix and trailing slashes removed.
///
/// `.` names the Land root itself, so it becomes the empty prefix every path
/// is under; leaving it as a literal dot would match nothing.
pub fn Fn(Root:&str) -> String {

	if Root == "." {
		return String::new();
	}

	M!(Take_Some_Or(Root.strip_prefix("./"), Rest, Root))
		.trim_end_matches('/')
		.to_string()
}
