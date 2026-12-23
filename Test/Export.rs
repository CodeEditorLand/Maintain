//! # LibraryMaintain::Test::Export: tests for `Build::Export`
//!
//! ## Contract
//!
//! - `Export::Run(<Plan>, <Context>)`: folds each planned step through its
//!   handler; `resolve` and `derive` report `Ran` with a 64-character hex
//!   digest, command and gate.
//! - Refuses an unknown hook by name when no handler matches (mechanism:
//!   `Result` carrying `unknown export hook: <Name>`).
//! - `Export::Handler_For(<Hook>)`: resolves every
//!   `Store::Procedure::Export_Handlers` hook and returns `None` for `retire`.
//! - `MUST` digest a present bundle or refuse its absence naming the path, and
//!   digest the profile for `settle`.
//! - `package` verifies the pre-existing distribution artefact a non-empty
//!   signing, notarization or updater setting asks for, and refuses naming the
//!   configured setting when the host cannot perform the check or the fixture
//!   bundle carries no verifiable artefact.
//! - Every declared export hook dispatches through `Handler_For` and the
//!   runner: a one-step plan for each `Store::Procedure::Export_Handlers` hook
//!   is marked `Ran` or `Refused`, never refused as an unknown hook; `retire`
//!   and an unknown hook have no handler.
//! - `distribution_script_verbs_are_declared`: `Script::Verb::Enum` exposes the
//!   `Sign`, `Notarize` and `Updater` names as `clap::ValueEnum` data, and
//!   `Script::Updater::Fn` signs updater artefacts, refuses an unsigned
//!   artefact without a signing key, and writes `bundle/updater/latest.json`
//!   from `LAND_UPDATER_BASE_URL`.
//!
//! ## Limits
//!
//! - The refusal test uses a one-step plan, so it does not assert that later
//!   steps stay `Pending`.
//! - Uses a temporary fixture root and does not exercise a real bundle build.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: the test functions share the `Planned`, `Context` and
//! `DispatchContext` fixtures.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{collections::HashMap, path::PathBuf};

use LibraryMaintain::Build::Export;

/// The planned steps for `Procedure/Export`.
fn Planned() -> Vec<Store::Step::Type> {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Export")
		.expect("the export port is declared");

	Store::Procedure::Plan(&Port, "debug-mountain", "input-abc")
		.expect("plans the export steps")
}

/// The fixture context the handlers digest.
fn Context() -> Export::Context {
	Export::Context {
		BuildArgs:Vec::new(),

		Config:LibraryMaintain::Configuration::Struct {
			Binary:None,

			BuildCommands:None,

			CLI:None,

			EnvironmentPrefixes:None,

			EnvironmentVariables:None,

			Features:None,

			Profiles:HashMap::new(),

			Templates:None,

			Version:String::from("1"),

			Workbench:None,
		},

		Constraint:Store::Constraint::Type {
			Forbidden:Vec::new(),

			Host:String::from("Desktop"),

			ID:String::from("Active"),

			Required:vec![
				String::from("CommandRelay"),
				String::from("Window"),
				String::from("DocumentService"),
			],
		},

		Environment:HashMap::new(),

		Knowledge:PathBuf::from("Knowledge.redb"),

		Profile:String::from("debug-mountain"),

		Rest:String::from("Rest"),

		Root:PathBuf::from("."),

		Selection:Store::Selection::Type {
			Composition:String::from("Desktop+Sky"),

			Host:String::from("Desktop"),

			ID:String::from("Active"),
		},
	}
}

/// Assert the first two export steps run in plan order with digests,
/// commands and gates.
#[test]
fn run_folds_the_first_two_steps_to_ran() {
	let Plan:Vec<Store::Step::Type> = Planned().into_iter().take(2).collect();

	assert_eq!(
		Plan.iter().map(|Each| Each.ID.as_str()).collect::<Vec<_>>(),
		vec!["Procedure/Export/resolve", "Procedure/Export/derive"],
		"the plan holds the first two steps"
	);

	let (Steps, Result) = Export::Run(&Plan, &Context());

	assert!(Result.is_ok(), "both pure steps run: {Result:?}");

	assert_eq!(Steps.len(), Plan.len(), "the fold keeps every step");

	assert_eq!(
		Steps.iter().map(|Each| Each.ID.as_str()).collect::<Vec<_>>(),
		vec!["Procedure/Export/resolve", "Procedure/Export/derive"],
		"the fold keeps the plan order"
	);

	let Resolve = Steps
		.iter()
		.find(|Each| Each.ID == "Procedure/Export/resolve")
		.expect("the resolve step survives");

	assert_eq!(Resolve.Outcome, "Ran");

	assert_eq!(
		Resolve.Digest,
		Projective::File::Digest_Of(
			"Desktop|CommandRelay,Window,DocumentService|"
		),
		"resolve digests the constraint row"
	);

	assert_eq!(Resolve.Digest.len(), 64);

	assert!(
		Resolve.Digest.chars().all(|Char| Char.is_ascii_hexdigit()),
		"resolve digest `{}` is hex",
		Resolve.Digest
	);

	assert_eq!(Resolve.Command, "Constraint::From");

	assert_eq!(Resolve.Gate, "cargo test -p Store --test Constraint");

	let Derive = Steps
		.iter()
		.find(|Each| Each.ID == "Procedure/Export/derive")
		.expect("the derive step survives");

	assert_eq!(Derive.Outcome, "Ran");

	assert_eq!(
		Derive.Digest,
		Projective::File::Digest_Of("Desktop+Sky|Desktop"),
		"derive digests the selection row"
	);

	assert_eq!(Derive.Digest.len(), 64);

	assert!(
		Derive.Digest.chars().all(|Char| Char.is_ascii_hexdigit()),
		"derive digest `{}` is hex",
		Derive.Digest
	);

	assert_eq!(Derive.Command, "Selection::Derive");

	assert_eq!(Derive.Gate, "cargo test -p Store --test Selection");
}

/// Assert an unknown export hook is refused by name and kept as a
/// `Refused` step.
#[test]
fn run_refuses_unknown_export_hook_by_name() {
	let mut PlannedSteps = Planned();

	let mut Step = PlannedSteps.remove(0);

	Step.ID = String::from("Procedure/Export/widget");

	let Plan = vec![Step];

	let (Steps, Result) = Export::Run(&Plan, &Context());

	assert_eq!(Steps.len(), Plan.len(), "the fold keeps every step");

	assert_eq!(
		Steps
			.iter()
			.find(|Each| Each.ID == "Procedure/Export/widget")
			.expect("the fabricated step survives")
			.Outcome,
		"Refused"
	);

	let Cause = Result.unwrap_err();

	assert_eq!(
		Cause, "unknown export hook: widget",
		"the refusal names the unknown hook, got: {Cause}"
	);
}

/// Assert every export hook name resolves to a handler.
#[test]
fn every_hook_resolves_to_a_handler() {
	for Hook in [
		"resolve", "derive", "compile", "stage", "build", "package", "verify",
		"settle",
	] {
		assert!(
			Export::Handler_For(Hook).is_some(),
			"Handler_For resolves `{Hook}`"
		);
	}
}

/// Assert `package` refuses an absent bundle by path and digests a present
/// one.
#[test]
fn package_digests_the_bundle_or_refuses_its_absence() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-export-package-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	// The package hook resolves the host's bundle layout (`.app` on macOS, an
	// installer directory on Windows and Linux); the fixture follows it.
	let Relative = match std::env::consts::OS {
		"macos" => "bundle/macos/Mountain.app",

		"windows" => "bundle/nsis",

		_ => "bundle/deb",
	};

	let Bundle = Root.join(format!("Element/Mountain/Target/debug/{Relative}"));

	let mut Fixture = Context();

	Fixture.Root = Root.clone();

	let Handler = Export::Handler_For("package").expect("package handler");

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the bundle is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("bundle absent"),
		"the refusal names the absence, got: {Cause}"
	);

	assert!(
		Cause.contains(&Bundle.display().to_string()),
		"the refusal names the path, got: {Cause}"
	);

	std::fs::create_dir_all(&Bundle).expect("creates the bundle directory");

	std::fs::write(Bundle.join("Mountain"), b"binary")
		.expect("writes the bundle binary");

	let Outcome = Handler(&Fixture).expect("digests the present bundle");

	assert_eq!(Outcome.Digest.len(), 64);

	assert!(
		Outcome.Digest.chars().all(|Char| Char.is_ascii_hexdigit()),
		"package digest `{}` is hex",
		Outcome.Digest
	);

	assert_eq!(Outcome.Command, "Publish::Digest");

	assert_eq!(Outcome.Gate, "bundle present");

	let _ = std::fs::remove_dir_all(&Root);
}

/// Runs the `package` handler with one distribution configuration and returns
/// the refusal the verification produces.
fn PackageRefusal(
	Binary:LibraryMaintain::Configuration::Binary::Struct,
) -> String {
	let mut Fixture = Context();

	Fixture.Root = std::env::temp_dir()
		.join(format!("maintain-export-distribution-{}", std::process::id()));

	Fixture.Config.Binary = Some(Binary);

	let Handler = Export::Handler_For("package").expect("package handler");

	match Handler(&Fixture) {
		Ok(_) => panic!("the distribution setting must be refused"),

		Err(Cause) => Cause,
	}
}

/// Assert `package` verifies each configured distribution setting and refuses
/// the fixture bundle when the artefact cannot be verified, naming the setting.
#[test]
fn package_verifies_configured_distribution_settings() {
	let Empty = || {
		LibraryMaintain::Configuration::Binary::Struct {
			IdentifierTemplate:None,

			NameTemplate:None,

			Notarize:None,

			Sign:None,

			Updater:None,

			VersionFormat:None,
		}
	};

	let MacOS = LibraryMaintain::Configuration::Binary::Struct {
		Sign:Some(LibraryMaintain::Configuration::Binary::Sign::Struct {
			Linux:None,

			MacOS:Some(
				LibraryMaintain::Configuration::Binary::Sign::MacOS::Struct {
					Entitlements:None,

					GatekeeperAssess:None,

					HardenedRuntime:None,

					Identity:Some(String::from("Developer ID Application")),
				},
			),

			Windows:None,
		}),

		..Empty()
	};

	assert!(
		PackageRefusal(MacOS).contains("binary.sign.macos.identity is set")
	);

	let Windows = LibraryMaintain::Configuration::Binary::Struct {
		Sign:Some(LibraryMaintain::Configuration::Binary::Sign::Struct {
			Linux:None,

			MacOS:None,

			Windows:Some(
				LibraryMaintain::Configuration::Binary::Sign::Windows::Struct {
					Certificate:Some(String::from("certificate.pfx")),

					TsaCanOnlyAccessURLs:None,

					Thumbprint:None,

					TimestampServer:None,
				},
			),
		}),

		..Empty()
	};

	assert!(
		PackageRefusal(Windows).contains("binary.sign.windows is configured")
	);

	let Linux = LibraryMaintain::Configuration::Binary::Struct {
		Sign:Some(LibraryMaintain::Configuration::Binary::Sign::Struct {
			Linux:Some(
				LibraryMaintain::Configuration::Binary::Sign::Linux::Struct {
					GPGKey:Some(String::from("key-id")),

					GPGPassphraseEnvironmentVariable:None,
				},
			),

			MacOS:None,

			Windows:None,
		}),

		..Empty()
	};

	assert!(PackageRefusal(Linux).contains("binary.sign.linux.gpg_key is set"));

	let Notarize = LibraryMaintain::Configuration::Binary::Struct {
		Notarize:Some(
			LibraryMaintain::Configuration::Binary::Notarize::Struct {
				MacOS:Some(
					LibraryMaintain::Configuration::Binary::Notarize::MacOS::Struct {
						AppleID:Some(String::from("dev@example.com")),

						Issuer:None,

						KeyID:None,

						KeyPath:None,

						PasswordEnvironmentVariable:None,

						TeamID:None,
					},
				),
			},
		),

		..Empty()
	};

	assert!(
		PackageRefusal(Notarize)
			.contains("binary.notarize.macos is configured")
	);

	let Updater = LibraryMaintain::Configuration::Binary::Struct {
		Updater:Some(LibraryMaintain::Configuration::Binary::Updater::Struct {
			Enabled:Some(true),

			Endpoints:None,

			Pubkey:Some(String::from("public-key")),
		}),

		..Empty()
	};

	assert!(
		PackageRefusal(Updater)
			.contains("binary.updater is enabled with a pubkey")
	);
}

/// Assert `settle` reports the profile digest, command and gate.
#[test]
fn settle_handler_digests_the_profile() {
	let Handler = Export::Handler_For("settle").expect("settle handler");

	let Outcome = Handler(&Context()).expect("settle names its digest");

	assert_eq!(
		Outcome.Digest,
		Projective::File::Digest_Of("settle|debug-mountain"),
		"settle digests the profile"
	);

	assert_eq!(Outcome.Digest.len(), 64);

	assert_eq!(Outcome.Command, "Export::Settle");

	assert_eq!(Outcome.Gate, "Every_Settled_Step_Has_A_Receipt");
}

/// A context whose handlers either finish without side effects or fail before
/// touching the tree: the web dispersion skips the Tauri build and the absent
/// store short-circuits the junction checks.
fn DispatchContext() -> (Export::Context, PathBuf) {
	let Root = std::env::temp_dir()
		.join(format!("maintain-export-dispatch-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let mut Fixture = Context();

	Fixture.Knowledge = Root.join("Knowledge.redb");

	Fixture.Profile = String::from("web-browser");

	Fixture.Rest = Root.join("Rest-absent").display().to_string();

	Fixture.Root = Root.clone();

	(Fixture, Root)
}

/// Assert every declared export hook resolves to a handler and a one-step
/// plan reaches that handler through the runner, while `retire` and an
/// unknown hook have none.
#[test]
fn every_export_hook_has_a_handler_arm() {
	let Plan = Planned();

	let (Fixture, Root) = DispatchContext();

	for Hook in Store::Procedure::Export_Handlers {
		assert!(
			Export::Handler_For(Hook).is_some(),
			"Handler_For resolves `{Hook}`"
		);

		let Step = Plan
			.iter()
			.find(|Each| Each.ID.rsplit('/').next() == Some(Hook))
			.unwrap_or_else(|| panic!("the plan has a step for `{Hook}`"))
			.clone();

		let (Steps, Outcome) = Export::Run(&[Step], &Fixture);

		if let Err(Cause) = &Outcome {
			assert!(
				!Cause.contains(&format!("unknown export hook: {Hook}")),
				"the runner dispatches `{Hook}` to its handler, got: {Cause}"
			);
		}

		let Folded = Steps
			.iter()
			.find(|Each| Each.ID.ends_with(&format!("/{Hook}")))
			.expect("the dispatched step survives");

		assert!(
			Folded.Outcome == "Ran" || Folded.Outcome == "Refused",
			"the runner marks `{Hook}` Ran or Refused, got: {}",
			Folded.Outcome
		);
	}

	assert!(
		Export::Handler_For("retire").is_none(),
		"retire is terminal and has no handler"
	);

	assert!(
		Export::Handler_For("bogus").is_none(),
		"an unknown hook has no handler"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Restores one process environment variable when dropped.
struct Environment {
	Key:String,

	Previous:Option<std::ffi::OsString>,
}

impl Environment {
	/// Set `Key` to `Value` and remember what to restore.
	fn Set(Key:&str, Value:&str) -> Self {
		let Previous = std::env::var_os(Key);

		unsafe {
			std::env::set_var(Key, Value);
		}

		Self { Key:Key.to_string(), Previous }
	}

	/// Unset `Key` and remember what to restore.
	fn Unset(Key:&str) -> Self {
		let Previous = std::env::var_os(Key);

		unsafe {
			std::env::remove_var(Key);
		}

		Self { Key:Key.to_string(), Previous }
	}
}

impl Drop for Environment {
	fn drop(&mut self) {
		match &self.Previous {
			Some(Value) => unsafe {
				std::env::set_var(&self.Key, Value);
			},

			None => unsafe {
				std::env::remove_var(&self.Key);
			},
		}
	}
}

/// Assert the distribution verbs are declared `ValueEnum` names and the
/// updater writes the manifest from the configured base URL, refusing an
/// unsigned artefact when no signing key is set.
#[test]
fn distribution_script_verbs_are_declared() {
	use clap::ValueEnum;

	use LibraryMaintain::Script::{Updater, Verb::Enum as Verb};

	for (Name, Variant) in [
		("Sign", Verb::Sign),
		("Notarize", Verb::Notarize),
		("Updater", Verb::Updater),
	] {
		assert_eq!(
			Variant
				.to_possible_value()
				.expect("a declared name")
				.get_name(),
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

	std::fs::write(
		format!("{}.sig", Artefact.display()),
		"RWQAAQIDBAUGBw==",
	)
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
		Some(
			format!("https://updates.example.test/releases/{Name}").as_str()
		),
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
		Ok(_) => panic!("an unsigned artefact without a signing key is refused"),

		Err(Cause) => Cause.to_string(),
	};

	assert!(
		Cause.contains("TAURI_SIGNING_PRIVATE_KEY"),
		"the refusal names the signing key variables, got: {Cause}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}
