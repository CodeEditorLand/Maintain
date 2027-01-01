//! # Test::Identity::Contract::Support::Key: One pair of build keys.

/// One pair of build keys.
#[derive(Deserialize)]
pub(crate) struct SupportKeyRow {
	/// The `Declared` profile's key.
	pub(crate) Declared: Identity::Digest::IdentityDigest,

	/// The `Sorted` profile's key.
	pub(crate) Sorted: Identity::Digest::IdentityDigest,
}

use serde::Deserialize;
