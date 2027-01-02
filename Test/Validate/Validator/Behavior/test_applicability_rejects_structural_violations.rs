//! # Test::Validate::Validator::Behavior::test_applicability_rejects_structural_violations: Test applicability rejects structural violations.

/// Test applicability rejects structural violations.
#[test]
fn test_applicability_rejects_structural_violations() {

	use Check::Test_Applicability::Validate_Profile;

	let Valid = serde_json::json!({
		"rules": [{
			"class": "known-upstream-defect",
			"evidence": "proof",
			"id": "good",
			"module": "vs/example/test",
			"reason": "why",
			"requires": {
				"brandProfile": "land-branded",
				"capabilities": { "git": true },
				"fixture": { "path": "a/b.css", "sha256": "0000000000000000000000000000000000000000000000000000000000000000" }
			},
			"titles": ["one"]
		}],
		"schema": "land.test.applicability.v1"
	});

	assert!(Validate_Profile(&Valid).is_ok());

	let Broken = serde_json::json!({
		"rules": [
			{
				"class": "not-a-class",
				"evidence": "",
				"id": "dup",
				"module": "vs/example/test",
				"reason": " ",
				"requires": {
					"brandProfile": [],
					"capabilities": { "git": "yes" },
					"fixture": { "path": "", "sha256": "xyz" },
					"unknownKey": true
				},
				"titlePatterns": ["("],
				"titles": ["same", "same"]
			},
			{
				"class": "intentional-variant",
				"evidence": "proof",
				"id": "dup",
				"module": "vs/example/test",
				"reason": "why"
			}
		],
		"schema": "wrong.schema"
	});

	let Problems = Validate_Profile(&Broken).expect_err("broken profile");

	let Joined = Problems.join("\n");

	for Expected in [
		"schema",

		"class must be one of",

		"reason must be a non-empty string",

		"evidence must be a non-empty string",

		"duplicate title",

		"invalid title pattern",

		"unknown requires key",

		"requires.brandProfile",

		"requires.capabilities.git must be a boolean",

		"requires.fixture.path",

		"requires.fixture.sha256",

		"declares no title",

		"duplicate rule id",
	] {
		assert!(
			Joined.contains(Expected),

			"missing {Expected:?} in:\n{Joined}"
		);
	}
}

use LibraryMaintain::Validate::Check;
