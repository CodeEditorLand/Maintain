//! # Test::Identity::Contract::Support::Vector: The schema-2 vector file.

/// The schema-2 vector file.
#[derive(Deserialize)]
pub(crate) struct SupportVectorRow {
	/// Every schema-2 case.
	pub(crate) Cases: Vec<crate::Support::Case::SupportCaseRow>,

	/// The recorded sorted vectors.
	pub(crate) Sorted: crate::Support::Recorded::SupportRecorded,
}

use serde::Deserialize;
