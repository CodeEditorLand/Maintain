//! # Test::Validate::TOML::repository_manifests_parse_with_the_expected_shapes: Repository manifests parse with the expected shapes.

/// Repository manifests parse with the expected shapes.
#[test]
fn repository_manifests_parse_with_the_expected_shapes() {
	let Profiles =
		Parse::TOML::TOML::Fn(&Read(".config/land/profiles.toml"), "profiles.toml")
			.expect("profiles");

	let Pairs = Profiles
		.get("pair")
		.and_then(toml::Value::as_table)
		.expect("pair table");

	assert!(!Pairs.is_empty(), "profiles pair table is non-empty");

	assert!(Pairs.values().all(|Each| {
		matches!(
			Each.get("cargo_profile").and_then(toml::Value::as_str),
			Some("dev" | "release")
		)
	}));

	let Pairings = Parse::TOML::TOML::Fn(
		&Read(".config/land/generated/pairings.toml"),
		"pairings.toml",
	)
	.expect("pairings");

	let Pairing_Rows = Pairings
		.get("pair")
		.and_then(toml::Value::as_table)
		.expect("pair table");

	assert!(!Pairing_Rows.is_empty(), "pairings table is non-empty");

	for Profile in Pairs.keys() {
		assert!(
			Pairing_Rows.contains_key(Profile),
			"pairing missing base profile {Profile}"
		);

		let Reactor_Key = format!("{Profile}-reactor");

		assert!(
			Pairing_Rows.contains_key(&Reactor_Key),
			"pairing missing reactor profile {Reactor_Key}"
		);
	}

	for Key in Pairing_Rows.keys() {
		let Base = Key.strip_suffix("-reactor").unwrap_or(Key.as_str());

		assert!(
			Pairs.contains_key(Base),
			"pairing {Key} must resolve to a declared profile"
		);
	}

	let Aliases = Parse::TOML::TOML::Fn(
		&Read(".config/land/generated/aliases.toml"),
		"aliases.toml",
	)
	.expect("aliases");

	let Alias_Rows = Aliases
		.get("alias")
		.and_then(toml::Value::as_table)
		.expect("alias table");

	assert!(!Alias_Rows.is_empty(), "aliases table is non-empty");

	assert!(Alias_Rows.keys().all(|Each| !Each.is_empty()));

	let Permissions = Parse::TOML::TOML::Fn(
		&Read("Element/Mountain/permissions/default.toml"),
		"permissions/default.toml",
	)
	.expect("permissions");

	let Permission_Rows = Permissions
		.get("permission")
		.and_then(toml::Value::as_array)
		.expect("permission array");

	assert!(
		Parse::TOML::Get_Path::Fn(&Permission_Rows[0], &["commands", "allow"])
			.and_then(toml::Value::as_array)
			.expect("allow list")
			.iter()
			.filter_map(toml::Value::as_str)
			.any(|Each| Each == "MountainIPCInvoke")
	);

	let Mountain = Parse::TOML::TOML::Fn(
		&Read("Element/Mountain/Cargo.toml"),
		"Element/Mountain/Cargo.toml",
	)
	.expect("mountain manifest");

	assert!(
		Parse::TOML::Get_Path::Fn(&Mountain, &["features", "ReactorBackend"])
			.and_then(toml::Value::as_array)
			.expect("ReactorBackend feature")
			.iter()
			.filter_map(toml::Value::as_str)
			.any(|Each| Each == "ReactorTerminal")
	);

	assert!(
		Parse::TOML::Get_Path::Fn(&Mountain, &["dependencies", "tauri", "features"])
			.and_then(toml::Value::as_array)
			.is_some()
	);

	assert_eq!(
		Parse::TOML::Get_Path::Fn(
			&Mountain,
			&["dependencies", "tauri", "default-features"]
		)
		.and_then(toml::Value::as_bool),
		Some(false)
	);

	assert!(
		Parse::TOML::Get_Path::Fn(
			&Mountain,
			&["build-dependencies", "MountainComposition"]
		)
		.is_some(),
		"Mountain build script must depend on the MountainComposition leaf"
	);

	assert!(
		Parse::TOML::Get_Path::Fn(&Mountain, &["build-dependencies", "Maintain"])
			.is_none(),
		"Mountain build script must not depend on Maintain"
	);

	assert!(
		Parse::TOML::Get_Path::Fn(&Mountain, &["build-dependencies", "Rest"]).is_none(),
		"Mountain build script must not depend on Rest"
	);
}

use ::ValidateModel::Parse;

use crate::Support::Core::Read::Fn as Read;
