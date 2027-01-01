//! # Policy::Scope::Discover::Fences::Fn: The fences `Resolved` states.
//!
//! ## Contract
//!
//! - `Method`: The fences `Resolved` states.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover::Fences`; the parent module owns the
//!   shared contract.

impl WalkFences {
	/// The fences `Resolved` states.
	pub(in crate::Policy::Scope::Discover) fn Fn(
		Resolved: &crate::Policy::MaintainPolicy,
	) -> Self {
		Self {
			Dangerous: Resolved.Dangerous.Dependents,

			Excluded: Resolved.Scope.Exclude.clone(),

			Repos: Resolved.Dangerous.Repos.clone(),
		}
	}
}

use prun::Crawl::Request::Respect;

use super::WalkFences;
