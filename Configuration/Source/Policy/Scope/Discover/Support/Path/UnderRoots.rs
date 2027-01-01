//! # Policy::Scope::Discover::UnderRoots: Whether `Rel` sits under one of the policy's roots.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Rel` sits under one of the policy's roots.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover`; the parent module owns the shared
//!   contract.

/// Whether `Rel` sits under one of the policy's roots.
pub fn Fn(Rel: &str, Roots: &[String]) -> bool {
	for Root in Roots {
		if Root.is_empty() || Rel == Root {
			return true;
		}

		if Rel.starts_with(&format!("{}/", Root)) {
			return true;
		}
	}

	false
}
