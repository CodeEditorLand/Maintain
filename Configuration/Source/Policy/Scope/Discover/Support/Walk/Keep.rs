//! # Policy::Scope::Discover::Keep: Whether one reached entry is a manifest the policy's roots admit.
//!
//! ## Contract
//!
//! - `Fn`: Whether one reached entry is a manifest the policy's roots admit.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover`; the parent module owns the shared
//!   contract.

/// Whether one reached entry is a manifest the policy's roots admit.
pub fn Fn(Each:&Entry, Roots:&[String]) -> bool {

	match Each.File {
		false => return false,

		true => {},
	}

	let Name = Each.Name.to_string_lossy();

	match crate::Policy::Scope::Discover::Support::Walk::Names::Const
		.iter()
		.any(|(Candidate, _)| *Candidate == Name.as_ref())

	{
		false => return false,

		true => {},
	}

	crate::Policy::Scope::Discover::Support::Path::UnderRoots::Fn(
		&crate::Policy::Scope::Discover::Support::Path::Below::Fn(
			Each.Relative,
		),

		Roots,
	)
}

use prun::Crawl::{
	self,
	Entry::Struct as Entry,
	Request::{Respect, Struct as Request},
};
