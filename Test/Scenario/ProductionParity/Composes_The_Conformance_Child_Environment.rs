//! # Test::Scenario::ProductionParity::Composes_The_Conformance_Child_Environment: the validated conformance map stays at its five allowed keys, the closed runtime baseline is disjoint from forbidden and validated keys and Compose overlays the validated map.

/// The validated conformance map stays at its five allowed keys, the closed runtime baseline is disjoint from forbidden and validated keys and Compose overlays the validated map.
#[test]
fn Composes_The_Conformance_Child_Environment() {
	use ::Scenario::ProductionParity::Environment;

	let Ports = Environment::Ports { CDP: 9333, REPL: 5052 };

	let Launch = Environment::Build_For(
		Environment::Profile::Conformance,
		"C:\\runs\\plan\\workspace",
		Some("C:\\runs\\plan\\profile-snapshot\\extensions"),
		"snapshot",
		Some(Ports),
	)
	.expect("conformance environment builds");

	assert_eq!(Launch.len(), 5);

	for Key in [
		"Smoke",
		"VSCODE_SMOKE_TEST_DRIVER",
		"USER_DATA_PATH",
		"LAND_TAURI_DISABLE_LODGE",
		"MountainSingleInstance",
		"LandTestMode",
		"Probe",
		"DisableExtensions",
		"Skip",
		"Extend",
		"Ship",
		"VSCODE_TEST",
		"ELECTRON_RUN_AS_NODE",
	] {
		assert!(!Launch.contains_key(Key));
	}

	for Key in Environment::PLATFORM_KEYS {
		assert!(
			!Environment::FORBIDDEN.contains(&Key),
			"platform key {Key} is forbidden"
		);

		assert!(
			!Environment::CONFORMANCE_FORBIDDEN.contains(&Key),
			"platform key {Key} is conformance-forbidden"
		);

		assert!(
			!Environment::CONFORMANCE_ALLOWED.contains(&Key),
			"platform key {Key} is a validated launch key"
		);
	}

	let Platform = Environment::Platform();

	for Key in Platform.keys() {
		assert!(
			Environment::PLATFORM_KEYS.contains(&Key.as_str()),
			"unexpected platform key {Key}"
		);

		assert!(!Launch.contains_key(Key));
	}

	let Child = Environment::Compose(&Launch);

	assert_eq!(Child.len(), Platform.len() + Launch.len());

	for (Key, Value) in &Launch {
		assert_eq!(Child.get(Key), Some(Value));
	}

	for (Key, Value) in &Platform {
		assert_eq!(Child.get(Key), Some(Value));
	}
}
