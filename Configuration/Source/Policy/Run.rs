//! # Policy::Run: the `Policy` command, one operation over the policy
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Operation>, <Write>, <Out>, <Check>) -> Type<()>`: run
//!   `Verb::Enum::Show` by resolving the policy and printing
//!   `Policy::Describe::Fn`, or `Verb::Enum::Schema` through
//!   `Policy::Schema::Fn` with the three flags.
//! - `MUST` resolve the policy only in the `Show` arm: `Schema` reads the
//!   types, never `Policy.json` (mechanism: `match` on `Operation`).
//! - `MUST NOT` choose a second root: the caller passes `LandRoot` and every
//!   arm uses it.
//!
//! ## Limits
//!
//! - Does not check or write `Policy.json` in the `Show` arm; the flags
//!   `Write`, `Out` and `Check` are honoured by the `Schema` arm alone.
//!
//! Because: `Schema` must work when `Policy.json` does not resolve, so
//! resolution is a precondition of one arm rather than of both.

use std::path::Path;

use crate::{
	Policy::{Schema, Verb},
	Runtime::Error::Result::Type,
};

/// Run one policy operation.
///
/// # Errors
///
/// Returns whatever `Policy::Load::Fn` returns for `Show`, and whatever
/// `Policy::Schema::Fn` returns for `Schema`.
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
