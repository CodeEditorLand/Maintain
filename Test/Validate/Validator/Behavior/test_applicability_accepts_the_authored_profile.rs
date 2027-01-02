//! # Test::Validate::Validator::Behavior::test_applicability_accepts_the_authored_profile: Test applicability accepts the authored profile.

/// Test applicability accepts the authored profile.
#[test]
fn test_applicability_accepts_the_authored_profile() {

	use Check::Test_Applicability::{Profile_Relative, Validate_File};

	let Summary = Validate_File(&Root().join(Profile_Relative))
		.expect("authored applicability profile is valid");

	assert!(Summary.Rules >= 8, "{Summary:?}");

	assert!(Summary.Titles > 0, "{Summary:?}");

	assert!(Summary.Conditional > 0, "{Summary:?}");
}

use LibraryMaintain::Validate::Check;

use crate::Support::Core::Root::Fn as Root;
