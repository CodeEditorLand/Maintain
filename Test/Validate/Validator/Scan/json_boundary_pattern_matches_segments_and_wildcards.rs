//! # Test::Validate::Validator::Scan::json_boundary_pattern_matches_segments_and_wildcards: JSON boundary pattern matches segments and wildcards.

/// JSON boundary pattern matches segments and wildcards.
#[test]
fn json_boundary_pattern_matches_segments_and_wildcards() {

	use Check::JSON_Boundary::Pattern_Matches;

	assert!(Pattern_Matches(
		"Element/Maintain/Configuration/Validate/**/*.json",

		"Element/Maintain/Configuration/Validate/Derivations.json"
	));

	assert!(Pattern_Matches(
		"Element/Maintain/Configuration/Validate/**/*.json",

		"Element/Maintain/Configuration/Validate/Baseline/shared-framework.json"
	));

	assert!(Pattern_Matches(
		"**/package.json",

		"Element/Sample/Source/Generated/package.json"
	));

	assert!(Pattern_Matches(
		"Element/**/Generated/**/*.certificate.json",

		"Element/Sky/Source/Generated/DTO/DTO.certificate.json"
	));

	assert!(!Pattern_Matches(
		"Element/**/Generated/**/*.certificate.json",

		"Element/Sky/Source/Generated/DTO/DTO.ts"
	));

	assert!(Pattern_Matches(
		"Element/Maintain/Model/*.json",

		"Element/Maintain/Model/Other.json"
	));

	assert!(!Pattern_Matches(
		"Element/Maintain/Model/*.json",

		"Element/Maintain/Other.json"
	));
}

use LibraryMaintain::Validate::Check;
