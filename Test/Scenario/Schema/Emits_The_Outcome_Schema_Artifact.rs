//! # Test::Scenario::Schema::Emits_The_Outcome_Schema_Artifact: the standalone outcome schema carries the typed assertion vocabulary and land.verification.outcome/1.

/// The standalone outcome schema carries the typed assertion vocabulary and land.verification.outcome/1.
#[test]
fn Emits_The_Outcome_Schema_Artifact() {
	let Text = ::Scenario::Assertion::JSON_Schema::Fn();

	let Value: serde_json::Value =
		serde_json::from_str(&Text).expect("outcome schema JSON parses");

	assert_eq!(Value["$id"], "land.verification.outcome/1");

	let Assertions = Value["$defs"]["Assertion"]["oneOf"]
		.as_array()
		.expect("assertion oneOf");

	for Kind in [
		"equal",
		"array-equal",
		"multiset-equal",
		"count",
		"unique",
		"unique-by-key",
		"exists",
		"absent",
		"numeric-bounds",
		"predicate",
	] {
		assert!(
			Assertions
				.iter()
				.any(|Item| { Item["properties"]["kind"]["const"] == Kind }),
			"schema must declare assertion kind {Kind}"
		);
	}

	assert_eq!(
		Value["$defs"]["Outcome"]["properties"]["schema"]["const"],
		"land.verification.outcome/1"
	);
}
