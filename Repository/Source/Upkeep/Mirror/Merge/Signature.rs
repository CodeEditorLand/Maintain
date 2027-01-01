//! # Repository::Upkeep::Mirror::Merge::Signature: the identity a merge commit carries
//!
//! ## Contract
//!
//! - `Fn(Handle: &git2::Repository, Target: &Repository::RepositoryRepository)
//!   -> Type<git2::Signature<'static>>`: return the repository's configured
//!   signature, falling back to `Maintain <Maintain@Editor.Land>`.
//! - Refuses a signature that cannot be built even with the fallback as
//!   `Enum::Git` naming the repository (mechanism: `Result` via `map_err`).
//!
//! ## Limits
//!
//! - Does not verify the configured identity against the remote or the commit's
//!   author.

/// The signature a merge commit is written with.
///
/// # Errors
///
/// Returns `Enum::Git` when neither the configured signature nor the
/// `Maintain` fallback can be built.
pub fn Fn(
	Handle: &git2::Repository,

	Target: &crate::RepositoryRepository,
) -> ErrorResultType<git2::Signature<'static>> {
	Handle
		.signature()
		.or_else(|_| git2::Signature::now("Maintain", "Maintain@Editor.Land"))
		.map_err(|Cause| {
			RuntimeErrorEnum::Git(format!(
				"signature {}: {}",
				Target.Name, Cause
			))
		})
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
