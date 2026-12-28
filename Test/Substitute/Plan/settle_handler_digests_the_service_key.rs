//! # Test::Substitute::Plan::settle_handler_digests_the_service_key: Assert the `settle` handler digests `settle|<Service>` and names its

/// Assert the `settle` handler digests `settle|<Service>` and names its
/// command and gate.
#[test]
fn Fn() {

	let Handler = Substitute::Pipeline::Handler_For::Fn("settle")
		.expect("settle handler");

	let Outcome = Handler(&crate::Support::Context::Fn())
		.expect("settle names its digest");

	assert_eq!(
		Outcome.Digest,

		Projective::File::Digest_Of::Fn(
			"settle|terminalService@vs/terminal.ts"
		)
	);

	assert_eq!(Outcome.Command, "Substitute::Settle");

	assert_eq!(Outcome.Gate, "Every_Settled_Step_Has_A_Receipt");
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use LibraryMaintain::Build::Driver::Substitute;
