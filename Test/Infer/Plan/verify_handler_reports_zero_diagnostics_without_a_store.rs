//! # Test::Infer::Plan::verify_handler_reports_zero_diagnostics_without_a_store: Assert the `verify` handler reports zero diagnostics without a store.

/// Assert the `verify` handler reports zero diagnostics without a store.
#[test]
fn Verify_Handler_Reports_Zero_Diagnostics_Without_A_Store() {

	let Handler =
		Infer::Pipeline::Handler_For::Fn("verify").expect("verify handler");

	let Outcome = Handler(&crate::Support::Context::Fn())
		.expect("verify without a store");

	assert_eq!(Outcome.Command, "Store::Build::Check::Run::Fn");

	assert_eq!(Outcome.Gate, "0 diagnostics");
}

use LibraryMaintain::Build::Driver::Infer;
