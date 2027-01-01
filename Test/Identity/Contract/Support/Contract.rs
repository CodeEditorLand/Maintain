//! # Test::Identity::Contract::Support::Contract: One recorded foreign contract.

/// One recorded foreign contract.
#[derive(Deserialize)]
pub(crate) struct SupportContractRow {
	/// The vector's name, used only in a failure message.
	pub(crate) Name: String,

	/// The domain string the recorded vector seals under.
	pub(crate) Domain: String,

	/// The value, already in the form the recorded functions leave it.
	pub(crate) Value: serde_json::Value,

	/// The recorded digest.
	pub(crate) Digest: Identity::Digest::IdentityDigest,
}

use serde::Deserialize;
