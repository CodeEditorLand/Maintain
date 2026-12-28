//! # Test::Identity::Contract::Support::Recorded: The recorded sorted vectors.

/// The recorded sorted vectors.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// Every recorded vector.
	pub(crate) Vectors:Vec<crate::Support::Contract::Struct>,
}

use serde::Deserialize;
