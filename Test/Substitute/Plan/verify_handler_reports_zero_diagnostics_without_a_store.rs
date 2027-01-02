//! # Test::Substitute::Plan::verify_handler_reports_zero_diagnostics_without_a_store: assert the `verify` handler reports `Store::Build::Check::Run::Fn` and `0 diagnostics` with no store file present

/// Assert the `verify` handler reports `Store::Build::Check::Run::Fn` and `0
/// diagnostics` with no store file present.
#[test]
fn Verify_Handler_Reports_Zero_Diagnostics_Without_A_Store() {
	let Handler = Substitute::Pipeline::Handler_For::Fn("verify")
		.expect("verify handler");

	let Outcome = Handler(&crate::Support::Context::Fn())
		.expect("verify without a store");

	assert_eq!(Outcome.Command, "Store::Build::Check::Run::Fn");

	assert_eq!(Outcome.Gate, "0 diagnostics");
}

use LibraryMaintain::Build::Driver::Substitute;
