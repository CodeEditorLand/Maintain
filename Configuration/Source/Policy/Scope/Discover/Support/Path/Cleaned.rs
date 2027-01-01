//! # Policy::Scope::Discover::Cleaned: The roots the policy names, cleaned for comparison.
//!
//! ## Contract
//!
//! - `Fn`: The roots the policy names, cleaned for comparison.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover`; the parent module owns the shared
//!   contract.

/// The roots the policy names, cleaned for comparison.
pub fn Fn(Resolved:&crate::Policy::MaintainPolicy) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	for Root in Resolved.Scope.Roots.iter().chain(Resolved.Scope.Extra.iter()) {
		Out.push(crate::Policy::Scope::Discover::Support::Path::Clean::Fn(
			Root,
		));
	}

	Out
}

use prun::Crawl::Request::Respect;

use ::Manifest::{
	Kind,
	ManifestManifest,
};
