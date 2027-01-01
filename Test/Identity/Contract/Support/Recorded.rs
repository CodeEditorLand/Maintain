//! # Test::Identity::Contract::Support::Recorded: The recorded sorted vectors.

/// The recorded sorted vectors.
#[derive(Deserialize)]
pub(crate) struct SupportRecorded {

	/// Every recorded vector.
	pub(crate) Vectors:Vec<crate::Support::Contract::SupportContractRow>,
}

use serde::Deserialize;
