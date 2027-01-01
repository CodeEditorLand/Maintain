//! # DeriveTransport::Transport::Extract::Entry::Reverse: Read the reverse route rows from the typed reverse owner.
//!
//! ## Contract
//!
//! - `Fn`: return the rows of `DeriveReverse::Reverse::Fn::Fn` (the same typed
//!   derivation that renders `ReverseRoutes.ts`), never by parsing the
//!   generated TypeScript text.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Entry`; the parent
//!   module owns the shared contract.

/// Read the reverse route rows from the typed reverse owner.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the reverse derivation refuses the policy,
/// Rest facts or sender scan.
pub fn Fn(
	LandRoot: &Path,
) -> ErrorResultType<
	Vec<::DeriveReverse::Reverse::Project::Route::Struct::ProjectRoute>,
> {
	::DeriveReverse::Reverse::Fn::Fn(LandRoot)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
