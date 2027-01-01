//! # Test::Identity::Derivation::Cases::JSONCarriesTheFullKeyAndTheRecord: Assert the JSON projection carries the full key and the record.

/// Assert the JSON projection carries the full key and the record.
#[test]
fn JSONCarriesTheFullKeyAndTheRecord() {
	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Minimal")
		.expect("the minimal case");

	let Rendered = Render::Fn(
		Render::Projection::RenderProjection::JSON,
		&Each.Identity,
		&Each.Build,
	);

	let Parsed: serde_json::Value =
		serde_json::from_str(&Rendered).expect("the envelope parses");

	assert_eq!(
		Parsed["Build"],
		serde_json::Value::String(Each.Build.Text().to_string())
	);

	assert_eq!(
		Parsed["Identity"],
		serde_json::from_str::<serde_json::Value>(&Each.Canonical)
			.expect("the canonical parses")
	);
}

use Identity::Render;

use crate::Support::Cases::Fn as Cases;
