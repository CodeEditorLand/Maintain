//! # Test::Validate::Support::Fixture::Shared_Framework_Baseline: Build the removal-only shared-framework ratchet baseline JSON.

/// Build the removal-only shared-framework ratchet baseline JSON.
pub(crate) fn Fn(Overrides: &[(&str, usize)]) -> String {
	use Check::Shared_Framework::Ratchet_Rules;

	let mut Rules = serde_json::Map::new();

	for Rule in Ratchet_Rules {
		let Count = Overrides
			.iter()
			.find(|(ID, _)| *ID == Rule.ID)
			.map(|(_, Count)| *Count)
			.unwrap_or(0);

		Rules.insert(Rule.ID.to_string(), serde_json::json!(Count));
	}

	serde_json::to_string(&serde_json::json!({
		"Policy": "removal-only",
		"Rules": serde_json::Value::Object(Rules),
		"Schema": 1
	}))
	.expect("baseline json")
}

use LibraryMaintain::Validate::Check;
