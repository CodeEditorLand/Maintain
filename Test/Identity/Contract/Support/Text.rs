//! # Test::Identity::Contract::Support::Text: One pair of canonical byte strings.

/// One pair of canonical byte strings.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// The `Declared` profile's bytes.
	pub(crate) Declared:String,

	/// The `Sorted` profile's bytes.
	pub(crate) Sorted:String,
}

use serde::Deserialize;
