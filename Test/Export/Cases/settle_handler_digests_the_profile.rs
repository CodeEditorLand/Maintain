//! # Test::Export::Cases::settle_handler_digests_the_profile: Assert `settle` reports the profile digest, command and gate.

/// Assert `settle` reports the profile digest, command and gate.
#[test]
fn Settle_Handler_Digests_The_Profile() {

	let Handler = Handler_For("settle").expect("settle handler");

	let Outcome = Handler(&crate::Support::Context::Fn())
		.expect("settle names its digest");

	assert_eq!(
		Outcome.Digest,

		Projective::File::Digest_Of::Fn("settle|debug-mountain"),

		"settle digests the profile"
	);

	assert_eq!(Outcome.Digest.len(), 64);

	assert_eq!(Outcome.Command, "Export::Settle");

	assert_eq!(Outcome.Gate, "Every_Settled_Step_Has_A_Receipt");
}

use LibraryMaintain::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;
