//! # Test::Infer::Plan::settle_handler_digests_the_profile: Assert the `settle` handler reports the profile digest, command and gate.

/// Assert the `settle` handler reports the profile digest, command and gate.
#[test]
fn Settle_Handler_Digests_The_Profile() {

	let Handler =
		Infer::Pipeline::Handler_For::Fn("settle").expect("settle handler");

	let Outcome = Handler(&crate::Support::Context::Fn())
		.expect("settle names its digest");

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of::Fn("settle|Infer"));

	assert_eq!(Outcome.Digest.len(), 64);

	assert_eq!(Outcome.Command, "Infer::Settle");

	assert_eq!(Outcome.Gate, "Every_Settled_Step_Has_A_Receipt");
}

use LibraryMaintain::Build::Driver::Infer;
