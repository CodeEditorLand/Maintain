//! # Test::Identity::Contract::Support::Key: One pair of build keys.

/// One pair of build keys.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// The `Declared` profile's key.
	pub(crate) Declared:Identity::Digest::Type,

	/// The `Sorted` profile's key.
	pub(crate) Sorted:Identity::Digest::Type,
}

use serde::Deserialize;
