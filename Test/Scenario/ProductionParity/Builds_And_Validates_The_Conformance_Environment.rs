//! # Test::Scenario::ProductionParity::Builds_And_Validates_The_Conformance_Environment: the conformance launch environment builds and validates its allowed keys and closed runtime baseline.

/// The conformance launch environment builds and validates its allowed keys and closed runtime baseline.
#[test]
fn Builds_And_Validates_The_Conformance_Environment() {
	use ::Scenario::ProductionParity::Environment;

	let Ports = Environment::Ports { CDP: 9333, REPL: 5052 };

	let Built = Environment::Build_For(
		Environment::Profile::Conformance,
		"C:\\runs\\plan\\workspace",
		Some("C:\\runs\\plan\\profile-snapshot\\extensions"),
		"snapshot",
		Some(Ports),
	)
	.expect("conformance environment builds");

	assert_eq!(
		Built.get("Open").map(String::as_str),
		Some("C:\\runs\\plan\\workspace")
	);

	assert_eq!(
		Built.get("Lodge").map(String::as_str),
		Some("C:\\runs\\plan\\profile-snapshot\\extensions")
	);

	assert_eq!(Built.get("CdpPort").map(String::as_str), Some("9333"));

	assert_eq!(Built.get("DebugREPL").map(String::as_str), Some("1"));

	assert_eq!(Built.get("DebugREPLPort").map(String::as_str), Some("5052"));

	let Gate = Environment::Validate_For(
		Environment::Profile::Conformance,
		&Built,
		"snapshot",
	);

	assert!(Gate.Pass, "{:?}", Gate.Failed);

	assert!(
		Gate.Checks.iter().any(|(Name, Pass)| {
			Name.as_str() == "cdpPortConfigured" && *Pass
		})
	);

	assert!(
		Gate.Checks.iter().any(|(Name, Pass)| {
			Name.as_str() == "debugReplEnabled" && *Pass
		})
	);

	// The production-parity profile keeps its original vocabulary.
	assert!(!Environment::Validate(&Built, "snapshot").Pass);

	// Conformance still refuses synthetic isolation keys.
	let mut Forbidden = Built.clone();

	Forbidden.insert(String::from("Smoke"), String::from("1"));

	Forbidden
		.insert(String::from("MountainSingleInstance"), String::from("Off"));

	let Forbidden_Gate = Environment::Validate_For(
		Environment::Profile::Conformance,
		&Forbidden,
		"snapshot",
	);

	assert!(!Forbidden_Gate.Pass);

	assert!(
		Forbidden_Gate.Failed.contains(&String::from("noSyntheticSmokeDriver"))
	);

	assert!(Forbidden_Gate.Failed.contains(&String::from("noForbiddenKeys")));

	assert!(
		Forbidden_Gate
			.Failed
			.contains(&String::from("noDebugREPLOrTestOverrides"))
	);

	assert!(
		Environment::Build_For(
			Environment::Profile::Conformance,
			"C:\\w",
			None,
			"live",
			None,
		)
		.is_err()
	);

	assert!(
		Environment::Build_For(
			Environment::Profile::Conformance,
			"C:\\w",
			None,
			"live",
			Some(Environment::Ports { CDP: 9333, REPL: 9333 }),
		)
		.is_err()
	);
}
