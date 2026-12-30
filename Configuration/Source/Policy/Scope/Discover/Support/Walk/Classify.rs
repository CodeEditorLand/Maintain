//! # Policy::Scope::Discover::Classify: Which ecosystem owns the manifest named by `Rel`.
//!
//! ## Contract
//!
//! - `Fn`: Which ecosystem owns the manifest named by `Rel`.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover`; the parent module owns the shared
//!   contract.

/// Which ecosystem owns the manifest named by `Rel`.
pub fn Fn(Rel:&str) -> Option<Kind::Enum> {
	let Name = Rel.rsplit('/').next()?;

	for (Candidate, Ecosystem) in
		crate::Policy::Scope::Discover::Support::Walk::Names::Const
	{
		if Candidate == Name {
			return Some(Ecosystem);
		}
	}

	None
}

use ::Generator::Runtime::Error::Result::Type;

use crate::Manifest::{Kind, Struct};
