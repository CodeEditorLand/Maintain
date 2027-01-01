//! # Test::Identity::Contract::Support::Vectors: The schema-2 vector file.

/// The schema-2 vector file.
pub(crate) fn Fn() -> crate::Support::Vector::SupportVectorRow {

	serde_json::from_str::<crate::Support::Vector::SupportVectorRow>(include_str!(
		"../../Fixture/Cases-v2.json"
	))
	.expect("the schema-2 vector file parses")
}
