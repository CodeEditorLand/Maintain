//! # Test::Identity::Contract::Support::Vector: The schema-2 vector file.

/// The schema-2 vector file.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// Every schema-2 case.
	pub(crate) Cases:Vec<crate::Support::Case::Struct>,

	/// The recorded sorted vectors.
	pub(crate) Sorted:crate::Support::Recorded::Struct,
}

use serde::Deserialize;
