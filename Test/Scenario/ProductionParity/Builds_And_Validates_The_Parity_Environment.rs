//! # Test::Scenario::ProductionParity::Builds_And_Validates_The_Parity_Environment: the launch-environment contract accepts snapshot and live environments and refuses forbidden keys.

/// The launch-environment contract accepts snapshot and live environments and refuses forbidden keys.
#[test]
fn Builds_And_Validates_The_Parity_Environment() {
	use ::Scenario::ProductionParity::Environment;

	let Snapshot = Environment::Build(
		"C:\\runs\\plan\\workspace",
		Some("C:\\runs\\plan\\profile-snapshot\\extensions"),
		"snapshot",
	)
	.expect("snapshot environment builds");

	assert_eq!(
		Snapshot.get("Open").map(String::as_str),
		Some("C:\\runs\\plan\\workspace")
	);

	assert_eq!(
		Snapshot.get("Lodge").map(String::as_str),
		Some("C:\\runs\\plan\\profile-snapshot\\extensions")
	);

	assert!(Environment::Validate(&Snapshot, "snapshot").Pass);

	let Live = Environment::Build(
		"C:\\runs\\plan\\workspace",
		Some("C:\\extensions"),
		"live",
	)
	.expect("live environment builds");

	assert!(!Live.contains_key("Lodge"));

	assert!(Environment::Validate(&Live, "live").Pass);

	assert!(
		Environment::Build("C:\\runs\\plan\\workspace", None, "snapshot")
			.is_err()
	);

	let mut Forbidden: BBTreeMap<String, String> = BBTreeMap::new();

	Forbidden.insert(String::from("Open"), String::from("C:\\w"));

	Forbidden.insert(String::from("Smoke"), String::from("1"));

	let Gate = Environment::Validate(&Forbidden, "snapshot");

	assert!(!Gate.Pass);

	assert!(Gate.Failed.contains(&String::from("noSyntheticSmokeDriver")));

	assert!(Gate.Failed.contains(&String::from("noForbiddenKeys")));
}

use bbtree::unsync::BBTreeMap;
