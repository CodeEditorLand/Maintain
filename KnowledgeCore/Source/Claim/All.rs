//! # Knowledge::Claim::All: every declared subscription in one snapshot
//!
//! ## Contract
//!
//! - `Fn(Store) -> Result<Vec<Store::Workflow::Claim::WorkflowClaim>, String>`:
//!   returns every declared claim from one snapshot.
//! - Refuses an absent store (mechanism: `Store.is_file` guard returns
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not verify that a producer exists beyond `Store::Runtime::Poll::Fn`'s
//!   readiness check.

/// Every declared subscription, read in the one snapshot open.
///
/// # Errors
///
/// Returns a message when the store file is absent or the snapshot cannot be
/// loaded.
pub fn Fn(
	Store: &Path,
) -> Result<Vec<Store::Workflow::Claim::WorkflowClaim>, String> {
	M!(Guard(Store.is_file(), format!("store absent: `{}`", Store.display())));

	let Snapshot = Store::Foundation::Snapshot::Load::Fn(Store)?;

	Ok(Snapshot.Claims)
}

use std::path::Path;
