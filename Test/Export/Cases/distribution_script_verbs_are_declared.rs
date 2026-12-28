//! # Test::Export::Cases::distribution_script_verbs_are_declared: Assert the distribution verbs are declared `ValueEnum` names and the updater writes the manifest from the configured base URL, refusing an unsigned artefact when no signing key is set.

/// Assert the distribution verbs are declared `ValueEnum` names and the
/// updater writes the manifest from the configured base URL, refusing an
/// unsigned artefact when no signing key is set.
#[test]
fn Fn() {

	for (Name, Variant) in [
		("Sign", Verb::Sign),

		("Notarize", Verb::Notarize),

		("Updater", Verb::Updater),
	] {
		assert_eq!(
			Variant.to_possible_value().expect("a declared name").get_name(),

			Name,

			"the {Name} script verb is declared"
		);

		assert!(
			Verb::from_str(Name, false).expect("the declared name parses")
				== Variant,

			"the {Name} script verb parses from its declared name"
		);
	}

	let Root = std::env::temp_dir()
		.join(format!("maintain-export-updater-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join(".vscode")).expect("config directory");

	std::fs::write(
		Root.join(".vscode/land-config.json"),

		r#"{"version":"1","binary":{"updater":{"enabled":true,"pubkey":"RWQAAQIDBAUGBw=="}},"profiles":{}}"#,
	)
	.expect("writes the configuration");

	std::fs::write(
		Root.join("Element/Mountain/tauri.conf.json"),

		r#"{"version":"9.9.9"}"#,
	)
	.expect("writes the tauri configuration");

	let (Relative, Name) = match std::env::consts::OS {
		"macos" => ("bundle/macos/Mountain.app.tar.gz", "Mountain.app.tar.gz"),

		"windows" => ("bundle/nsis/Mountain.exe", "Mountain.exe"),

		_ => ("bundle/deb/mountain.deb", "mountain.deb"),
	};

	let Artefact =
		Root.join(format!("Element/Mountain/Target/debug/{Relative}"));

	if let Some(Parent) = Artefact.parent() {
		std::fs::create_dir_all(Parent).expect("artefact directory");
	}

	std::fs::write(&Artefact, b"artifact").expect("writes the artefact");

	std::fs::write(format!("{}.sig", Artefact.display()), "RWQAAQIDBAUGBw==")
		.expect("writes the signature");

	let _Base = Environment::Set(
		"LAND_UPDATER_BASE_URL",

		"https://updates.example.test/releases/",
	);

	let _Publish = Environment::Unset("LAND_UPDATER_PUBLISH_DIR");

	let _Level = Environment::Unset("BundleLevel");

	let _Private = Environment::Unset("TAURI_SIGNING_PRIVATE_KEY");

	let _PrivatePath = Environment::Unset("TAURI_SIGNING_PRIVATE_KEY_PATH");

	let Result = Updater::Fn(&Root, false);

	assert!(Result.is_ok(), "the updater writes the manifest: {Result:?}");

	let ManifestPath =
		Root.join("Element/Mountain/Target/debug/bundle/updater/latest.json");

	let Manifest:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(&ManifestPath).expect("writes latest.json"),
	)
	.expect("the manifest is JSON");

	assert_eq!(
		Manifest.get("version").and_then(|Each| Each.as_str()),

		Some("9.9.9")
	);

	let Platforms = Manifest
		.get("platforms")
		.and_then(|Each| Each.as_object())
		.expect("the manifest carries platforms");

	assert_eq!(Platforms.len(), 1, "one entry per host updater target");

	let Entry = Platforms.values().next().expect("the host entry");

	assert_eq!(
		Entry.get("url").and_then(|Each| Each.as_str()),

		Some(format!("https://updates.example.test/releases/{Name}").as_str()),

		"the manifest URL comes from LAND_UPDATER_BASE_URL"
	);

	assert_eq!(
		Entry.get("signature").and_then(|Each| Each.as_str()),

		Some("RWQAAQIDBAUGBw=="),

		"the verified signature enters the manifest"
	);

	std::fs::remove_file(format!("{}.sig", Artefact.display()))
		.expect("removes the signature");

	let Cause = match Updater::Fn(&Root, false) {
		Ok(_) => {
			panic!("an unsigned artefact without a signing key is refused")
		},

		Err(Cause) => Cause.to_string(),
	};

	assert!(
		Cause.contains("TAURI_SIGNING_PRIVATE_KEY"),

		"the refusal names the signing key variables, got: {Cause}"
	);

	let _ = std::fs::remove_dir_all(&Root);

	use clap::ValueEnum;

	use LibraryMaintain::Script::{
		Contract::Verb::Enum as Verb,
		Release::Updater,
	};
}

use crate::Support::Environment::Struct as Environment;
