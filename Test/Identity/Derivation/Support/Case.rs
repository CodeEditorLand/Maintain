//! # Test::Identity::Derivation::Support::Case: One vector case as the file states it.

/// One vector case as the file states it.
#[derive(Deserialize)]
pub(crate) struct SupportCaseRowType {
	/// The case's name, used only in a failure message.
	pub(crate) Name: String,

	/// The record the case is derived from.
	pub(crate) Identity: Identity::IdentityIdentity,

	/// The canonical bytes the record must produce.
	pub(crate) Canonical: String,

	/// The full build key the canonical bytes must produce.
	pub(crate) Build: Identity::Digest::IdentityDigest,
}

use serde::Deserialize;
