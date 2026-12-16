//! # Policy::Run: the `Policy` command, one operation over the policy
//!
//! ## What this is
//!
//! The dispatcher: one operation, the root, and the three flags the schema
//! half honours.
//!
//! ## Why it exists
//!
//! `Show` needs the file resolved, and `Schema` must work when the file does
//! not resolve - a schema that cannot be printed from a broken policy is
//! useless exactly when it is needed. Keeping the two arms here means the
//! resolution happens in one arm instead of being a precondition of both.
//!
//! ## What it refuses
//!
//! - A second root: the caller resolves it, so every arm reads the same one.
//! - A schema that needs the file: `Schema` reads the types, never
//!   `Policy.json`.
//! - A silent write: the arm that writes prints the path it wrote.

use std::path::Path;

use crate::{
	Policy::{Schema, Verb},
	Runtime::Error::Result::Type,
};

/// Run one policy operation.
pub fn Fn(
	LandRoot:&Path,

	Operation:Verb::Enum,

	Write:bool,

	Out:Option<&Path>,

	Check:bool,
) -> Type<()> {
	match Operation {
		Verb::Enum::Show => {
			let Resolved = crate::Policy::Load::Fn(LandRoot)?;

			println!("{}", crate::Policy::Describe::Fn(&Resolved));

			Ok(())
		},

		Verb::Enum::Schema => Schema::Fn(LandRoot, Write, Out, Check),
	}
}
