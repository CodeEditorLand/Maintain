//! # Test::Substitute::Plan::verify_handler_reports_zero_diagnostics_without_a_store: Assert the `verify` handler reports `Store::Build::Check::Run::Fn` and `0

/// Assert the `verify` handler reports `Store::Build::Check::Run::Fn` and `0
/// diagnostics` with no store file present.
#[test]
fn Fn() {

	let Handler = Substitute::Pipeline::Handler_For::Fn("verify")
		.expect("verify handler");

	let Outcome = Handler(&crate::Support::Context::Fn())
		.expect("verify without a store");

	assert_eq!(Outcome.Command, "Store::Build::Check::Run::Fn");

	assert_eq!(Outcome.Gate, "0 diagnostics");
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use LibraryMaintain::Build::Driver::Substitute;
