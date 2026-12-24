//! # Policy::Scope::Discover::Fences::Fn: The fences `Resolved` states.
//!
//! ## Contract
//!
//! - `Method`: The fences `Resolved` states.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover::Fences`; the parent module owns the shared contract.

use prun::Crawl::{
	self,
	Entry::Struct as Entry,
	Request::{Respect, Struct as Request},
};

use crate::{
	Manifest::{Kind, Struct},
	Runtime::Error::Result::Type,
};

use super::Struct;

impl Struct {
	/// The fences `Resolved` states.
	pub(in crate::Policy::Scope::Discover) fn Fn(Resolved:&crate::Policy::Struct) -> Self {
		Self {
			Dangerous:Resolved.Dangerous.Dependents,

			Excluded:Resolved.Scope.Exclude.clone(),

			Repos:Resolved.Dangerous.Repos.clone(),
		}
	}
}
