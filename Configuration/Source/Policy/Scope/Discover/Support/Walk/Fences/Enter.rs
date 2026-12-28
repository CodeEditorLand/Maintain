//! # Policy::Scope::Discover::Fences::Enter: Whether the walk may enter one directory.
//!
//! ## Contract
//!
//! - `Method`: Whether the walk may enter one directory.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover::Fences`; the parent module owns the
//!   shared contract.

impl Struct {

	/// Whether the walk may enter one directory.
	///
	/// A refused directory is never opened, so this is the only place a
	/// pruned subtree costs anything.
	pub(in crate::Policy::Scope::Discover) fn Enter(
		&self,

		Each:&Entry,
	) -> bool {
		let Name = Each.Name.to_string_lossy();

		match self.Excluded.iter().any(|Each| Each.as_str() == Name.as_ref()) {
			false => {},

			// Only the vendored tree itself is re-opened by `dangerous`, and
			// only so the roots below it can be reached. Every other excluded
			// name stays excluded, at any depth, in either policy.
			true => {
				match self.Dangerous && Name.as_ref() == "Dependency" {
					true => {},

					false => return false,
				}
			},
		}

		match Each.Relative.components().any(|Part| {
			crate::Policy::Scope::Discover::Support::Path::IsVendor::Fn(Part)
		}) {
			false => return true,

			true => {},
		}

		// The fork below `Dependency/` is not ours to walk: with the fence
		// down it is refused outright, and with it up only the roots the
		// policy names are opened.
		match self.Dangerous {
			false => return false,

			true => {},
		}

		match Each
			.Relative
			.components()
			.next()
			.map(crate::Policy::Scope::Discover::Support::Path::IsVendor::Fn)

		{
			Some(true) => {},

			// A vendored tree below the root is not one the policy names.
			_ => return false,
		}

		let At = crate::Policy::Scope::Discover::Support::Path::Below::Fn(
			Each.Relative,
		);

		self.Repos.iter().any(|Repository| {
			At == *Repository
				|| At.starts_with(&format!("{}/", Repository))

				|| Repository.starts_with(&format!("{}/", At))
		})
	}
}

use prun::Crawl::{
	self,
	Entry::Struct as Entry,
	Request::{Respect, Struct as Request},
};

use super::Struct;
