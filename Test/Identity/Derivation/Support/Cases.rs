//! # Test::Identity::Derivation::Support::Cases: Every case in the published vector file.

/// Every case in the published vector file.
pub(crate) fn Fn() -> Vec<crate::Support::Case::SupportCaseRowType> {

	serde_json::from_str::<crate::Support::Vector::SupportVectorRowType>(include_str!(
		"../../Fixture/Cases.json"
	))
	.expect("the vector file parses")
	.Cases
}
