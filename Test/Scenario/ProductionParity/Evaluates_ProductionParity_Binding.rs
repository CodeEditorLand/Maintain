//! # Test::Scenario::ProductionParity::Evaluates_ProductionParity_Binding: the production parity binding matches the executable hashes, build hash, process id and effective extension root.

/// The production parity binding matches the executable hashes, build hash, process id and effective extension root.
#[test]
fn Evaluates_ProductionParity_Binding() {
	use ::Scenario::ProductionParity::Binding;
	use serde_json::json;

	let Package = json!({
		"build": {"declaredExecutableSHA256": "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"},
		"executableExists": true,
		"executableSHA256": "ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789",
		"launchExecuted": false
	});

	let Extensions = json!({
		"directory": "C:\\extensions",
		"exists": true,
		"prettierExtensionValid": true,
		"prettierExtensionVersion": "12.4.0"
	});

	let Good = Binding::Evaluate(
		&Package,
		&Extensions,
		&Binding::Request {
			Expected_SHA256: Some(String::from(
				"ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789",
			)),
			Expected_PID: Some(42),
			Expected_Extension_Root: Some(String::from("c:/extensions")),
			Require_Prettier: true,
			Require_Launch: false,
			Process_ID: Some(42),
		},
	);

	assert!(Good.Pass, "{:?}", Good.Failed);

	assert_eq!(Good.Value["checks"]["expectedSHA256Matches"]["pass"], true);

	let Bad = Binding::Evaluate(
		&Package,
		&Extensions,
		&Binding::Request {
			Expected_SHA256: Some(String::from("FFFF")),
			Expected_PID: Some(43),
			Expected_Extension_Root: Some(String::from("C:\\other")),
			Require_Prettier: true,
			Require_Launch: true,
			Process_ID: Some(42),
		},
	);

	assert!(!Bad.Pass);

	assert!(Bad.Failed.contains(&String::from("expectedSHA256Matches")));

	assert!(Bad.Failed.contains(&String::from("launchExecuted")));

	assert!(Bad.Failed.contains(&String::from("processIDMatchesExpected")));

	assert!(
		Bad.Failed.contains(&String::from("effectiveExtensionRootMatches"))
	);
}
