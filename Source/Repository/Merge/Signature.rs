//! # Repository::Merge::Signature: the identity a merge commit carries
//!
//! ## What this is
//!
//! The repository's configured signature, with the house fallback when the
//! configuration names none.
//!
//! ## Why it exists
//!
//! A merge commit needs an author and a committer; a fresh clone may carry
//! neither. The fallback is the same identity `Save` uses, so a sweep never
//! fails on a machine that has not configured git.
//!
//! ## What it refuses
//!
//! - A signature that cannot be built at all: an error naming the
//!   repository, because a commit without an identity is not a commit.
//!
//! Implementation detail: `Fn` is the only function here.

use crate::Runtime::Error::{Enum, Result::Type};

/// The signature a merge commit is written with.
pub fn Fn(
	Handle:&git2::Repository,

	Target:&crate::Repository::Struct,
) -> Type<git2::Signature<'static>> {
	Handle
		.signature()
		.or_else(|_| git2::Signature::now("Maintain", "Maintain@Editor.Land"))
		.map_err(|Cause| {
			Enum::Git(format!("signature {}: {}", Target.Name, Cause))
		})
}
