//! # Maintain::Test::Identity::Capture: the record the real tree produces
//!
//! ## Contract
//!
//! - `Capture::Fn(<Inventory>, <Environment>)`: reads snapshot, configuration,
//!   dependency and revision for this package and returns the record with its
//!   evidence.
//! - `MUST` be stable across calls, report schema `Current`, product
//!   `Maintain`, version `0.0.1`, and lower-case 64-character digests.
//! - `MUST` report `Composition` as `Unresolved` and `Configuration` as
//!   `Partial` when nothing selects providers.
//! - `MUST NOT` watch an absent path or a Cargo-set variable as a Cargo
//!   directive, while still moving the key when a Cargo value changes.
//! - Refuses configuration when the caller cannot state a value or the
//!   inventory omits a name (mechanism: `Result` with `Error::Enum::Refused`);
//!   refuses a bad compiler lookup with `Error::Enum::Command`.
//!
//! ## Limits
//!
//! - Runs against this checkout, not a pinned commit, so revision digests are
//!   checked by shape rather than value.
//! - Does not assert every evidence field, only the snapshot, configuration and
//!   lock relationships.
//!
//! Test harness: the test functions share the `Environment`, `Package`,
//! `InventoryOf` and `Captured` fixtures.
//!
//! Because: a test process is not a build script, so the environment Cargo
//! would supply is stated by the test.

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

use std::cell::RefCell;

use Maintain::Identity::{
	Capture,
	Configuration,
	Coverage,
	Dependency,
	Digest,
	Error,
	Fingerprint,
	Inventory,
	Profile,
	Schema,
	Snapshot,
	Struct,
};

/// The configuration a Cargo build script would state, as the test states it.
fn Environment(Name:&str) -> Option<String> {
	let Value = match Name {
		"TARGET" => "aarch64-apple-darwin",

		"HOST" => "aarch64-apple-darwin",

		"PROFILE" => "release",

		"OPT_LEVEL" => "3",

		"DEBUG" => "false",

		"CARGO_CFG_PANIC" => "unwind",

		"CARGO_CFG_TARGET_FEATURE" => "aes,neon",

		_ => return None,
	};

	Some(Value.to_string())
}

/// The package the test runs in, as the build script states it.
fn Package() -> std::path::PathBuf {
	std::env::current_dir().expect("the test has a working directory")
}

/// The inventory of this package.
fn InventoryOf() -> Inventory::Struct {
	Inventory::Fn(&Package()).expect("the inventory reads this package")
}

/// The record this checkout produces.
fn Captured() -> Struct {
	Capture::Fn(&InventoryOf(), Environment)
		.expect("the capture reads this package")
		.0
}

/// Assert the snapshot of this package is read without error.
#[test]
fn SnapshotReadsThisCheckout() {
	match Snapshot::Fn(&InventoryOf()) {
		Ok(_) => {},

		Err(Each) => panic!("the snapshot refused: {Each:?}"),
	}
}

/// Assert the inventory declares the lockfile, `Source` directory,
/// references, directives and a revision digest the capture reads.
#[test]
fn TheInventoryDeclaresWhatTheCaptureReads() {
	let Inventory = InventoryOf();

	let (Record, _) = Capture::Fn(&Inventory, Environment)
		.expect("the capture reads this package");

	let Lines = Inventory::Directive::Fn(&Inventory);

	assert!(Inventory.Files.iter().any(|Each| Each.ends_with("Cargo.lock")));

	assert!(Inventory.Directories.iter().any(|Each| Each == "Source"));

	assert!(!Inventory.References.is_empty());

	assert!(Inventory.Lock.is_some());

	assert!(Lines.iter().any(|Each| Each == "cargo:rerun-if-changed=Source"));

	assert!(Lines.iter().any(|Each| {
		Each.contains("Cargo.lock")
			&& Each.starts_with("cargo:rerun-if-changed=")
	}));

	assert!(Record.Revision.Digest().is_some());
}

/// Assert an absent lockfile is declared and never emitted as a
/// `rerun-if-changed` directive.
#[test]
fn AnAbsentPathIsDeclaredAndNotWatched() {
	let Inventory = InventoryOf();

	// The package has no lockfile of its own: the workspace's sits above it,
	// and the path that was looked for and not found is a declared absence.
	assert!(!Inventory.Absent.is_empty());

	assert!(Inventory.Absent.iter().all(|Each| Each.ends_with("Cargo.lock")));

	// Cargo treats a declared path that does not exist as stale on every
	// build, so the absence is recorded in the identity and never watched.
	let Lines = Inventory::Directive::Fn(&Inventory);

	for Each in &Inventory.Absent {
		assert!(
			!Lines
				.iter()
				.any(|Line| Line == &format!("cargo:rerun-if-changed={Each}")),
			"{Each} is absent, so watching it would rerun every build"
		);
	}
}

/// Assert the reader asks for exactly the environment names the inventory
/// declares.
#[test]
fn TheReaderAsksOnlyForTheDeclaredNames() {
	let Inventory = InventoryOf();

	let Asked:RefCell<Vec<String>> = RefCell::new(Vec::new());

	let _ = Configuration::Read::Fn(
		Schema::Type::Current,
		Profile::Enum::Declared,
		&Inventory,
		|Name| {
			Asked.borrow_mut().push(Name.to_string());

			Environment(Name)
		},
	);

	let mut Asked = Asked.into_inner();

	Asked.sort();

	let mut Declared:Vec<String> =
		Inventory.Environment.iter().map(|Each| Each.Name.clone()).collect();

	Declared.sort();

	assert_eq!(
		Asked, Declared,
		"the reader asks for exactly the declared names"
	);
}

/// Assert a required name the inventory omits is refused with a reason
/// naming it.
#[test]
fn ANameTheInventoryOmitsIsRefused() {
	let mut Inventory = InventoryOf();

	Inventory.Environment.retain(|Each| Each.Name != "TARGET");

	match Configuration::Read::Fn(
		Schema::Type::Current,
		Profile::Enum::Declared,
		&Inventory,
		Environment,
	) {
		Err(Error::Enum::Refused(Reason)) => {
			assert!(Reason.contains("TARGET"), "{Reason}");
		},

		Err(Each) => panic!("the refusal named something else: {Each:?}"),

		Ok(_) => panic!("the reader stated a target the inventory omits"),
	}
}

/// Assert a compiler lookup that fails is refused as a command error naming
/// the compiler path.
#[test]
fn TheCompilerIsReadThroughTheSameLookup() {
	let Result = Configuration::Read::Fn(
		Schema::Type::Current,
		Profile::Enum::Declared,
		&InventoryOf(),
		|Name| {
			match Name {
				"RUSTC" => Some("/nonexistent/rustc-maintain".to_string()),

				_ => Environment(Name),
			}
		},
	);

	match Result {
		Err(Error::Enum::Command(Reason)) => {
			assert!(Reason.contains("/nonexistent/rustc-maintain"), "{Reason}");
		},

		Err(Each) => panic!("the refusal named something else: {Each:?}"),

		Ok(_) => panic!("the compiler was not the one the lookup stated"),
	}
}

/// Assert a Cargo-set value is not watched as an environment directive, the
/// external variables are watched, and changing it moves the key.
#[test]
fn ACargoValueIsNotWatchedButStillMovesTheKey() {
	let Inventory = InventoryOf();

	let Lines = Inventory::Directive::Fn(&Inventory);

	assert!(
		!Lines.iter().any(|Each| Each == "cargo:rerun-if-env-changed=TARGET"),
		"Cargo sets TARGET, so a directive for it claims a dependency that is \
		 not one"
	);

	for Each in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC"] {
		assert!(
			Lines.iter().any(|Line| {
				Line == &format!("cargo:rerun-if-env-changed={Each}")
			}),
			"{Each} is set from outside Cargo, so it is watched"
		);
	}

	let First = Configuration::Read::Fn(
		Schema::Type::Current,
		Profile::Enum::Declared,
		&Inventory,
		Environment,
	)
	.expect("the configuration is stated")
	.1;

	let Second = Configuration::Read::Fn(
		Schema::Type::Current,
		Profile::Enum::Declared,
		&Inventory,
		|Name| {
			match Name {
				"TARGET" => Some("x86_64-unknown-linux-gnu".to_string()),

				_ => Environment(Name),
			}
		},
	)
	.expect("the configuration is stated")
	.1;

	assert_ne!(First.Digest(), Second.Digest());
}

/// Assert a missing lockfile degrades dependency coverage and creating it
/// moves the identity.
#[test]
fn AMissingLockfileDegradesAndItsCreationMovesTheIdentity() {
	let Package = std::env::temp_dir()
		.join(format!("Maintain-Identity-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Package);

	std::fs::create_dir_all(&Package)
		.expect("the temporary package is writable");

	let Lock = Package.join("Cargo.lock");

	let Absent = Inventory::Fn(&Package)
		.expect("a package with no lockfile is declared");

	assert!(Absent.Lock.is_none());

	assert!(Absent.Absent.iter().any(|Each| Each.ends_with("Cargo.lock")));

	assert!(
		Dependency::Fn(Schema::Type::Current, Profile::Enum::Declared, &Absent)
			.is_err()
	);

	let (Before, _) =
		Capture::Fn(&Absent, Environment).expect("the capture still succeeds");

	assert!(matches!(Before.Dependency, Coverage::Enum::Unresolved));

	std::fs::write(&Lock, "version = 4\n").expect("the lockfile is writable");

	let Present =
		Inventory::Fn(&Package).expect("the inventory reads the package again");

	assert!(Present.Lock.is_some());

	assert!(Present.Absent.is_empty());

	let (After, _) =
		Capture::Fn(&Present, Environment).expect("the capture still succeeds");

	assert!(After.Dependency.Digest().is_some());

	assert_ne!(Fingerprint::Fn(&Before), Fingerprint::Fn(&After));

	std::fs::remove_dir_all(&Package)
		.expect("the temporary package is removable");
}

/// Assert the returned evidence matches the record's revision and
/// configuration digests and the inventory's lockfile.
#[test]
fn TheEvidenceIsReturned() {
	let Inventory = InventoryOf();

	let (Record, Evidence) = Capture::Fn(&Inventory, Environment)
		.expect("the capture reads this package");

	let Snapshot = Evidence.Snapshot.expect("the snapshot was read");

	let Configuration =
		Evidence.Configuration.expect("the configuration was read");

	assert_eq!(
		Record.Revision.Digest().expect("a revision digest"),
		&Maintain::Identity::Snapshot::Digest::Fn(
			Record.Schema,
			Profile::Enum::Declared,
			&Snapshot
		)
	);

	assert_eq!(
		Record.Configuration.Digest().expect("a configuration digest"),
		&Maintain::Identity::Configuration::Digest::Fn(
			Record.Schema,
			Profile::Enum::Declared,
			&Configuration
		)
	);

	assert_eq!(Evidence.Lock, Inventory.Lock);
}

/// Assert the embedded version record round-trips and matches its build key
/// and version projection.
#[test]
fn TheEmbeddedRecordIsTheSameIdentity() {
	let Envelope:serde_json::Value =
		serde_json::from_str(Maintain::CLI::Version::Record)
			.expect("the embedded record parses");

	let Build = Envelope["Build"]
		.as_str()
		.expect("the envelope states a build key")
		.to_string();

	assert_eq!(Build.len(), 64);

	let Record:Struct = serde_json::from_value(Envelope["Identity"].clone())
		.expect("the record round-trips");

	assert_eq!(Maintain::Identity::Fingerprint::Fn(&Record).Text(), Build);

	assert_eq!(
		Maintain::CLI::Version::Identity,
		format!("{}+Build.{}", Record.Version, &Build[..12])
	);
}

/// Assert two captures of this checkout produce equal domain digests and
/// fingerprint.
#[test]
fn CaptureIsStable() {
	let First = Captured();

	let Second = Captured();

	assert_eq!(First.Revision.Digest(), Second.Revision.Digest());

	assert_eq!(First.Dependency.Digest(), Second.Dependency.Digest());

	assert_eq!(First.Configuration.Digest(), Second.Configuration.Digest());

	assert_eq!(Fingerprint::Fn(&First), Fingerprint::Fn(&Second));
}

/// Assert the record names the current schema, `Maintain` and version
/// `0.0.1`.
#[test]
fn ProductAndVersionComeFromCargo() {
	let Each = Captured();

	assert_eq!(Each.Schema, Schema::Type::Current);

	assert_eq!(Each.Product, "Maintain");

	assert_eq!(Each.Version, "0.0.1");
}

/// Assert composition is `Unresolved` and carries no digest.
#[test]
fn CompositionIsUnresolved() {
	let Each = Captured();

	assert!(matches!(Each.Composition, Coverage::Enum::Unresolved));

	assert!(Each.Composition.Digest().is_none());
}

/// Assert configuration coverage is `Partial` with a 64-character digest.
#[test]
fn ConfigurationAdmitsItsGaps() {
	let Each = Captured();

	assert!(matches!(Each.Configuration, Coverage::Enum::Partial(_)));

	assert_eq!(
		Each.Configuration
			.Digest()
			.expect("a partial configuration still has a digest")
			.Text()
			.len(),
		64
	);
}

/// Assert dependency coverage is `Complete` with a 64-character digest.
#[test]
fn DependencyIsTheLockfile() {
	let Each = Captured();

	assert!(matches!(Each.Dependency, Coverage::Enum::Complete(_)));

	assert_eq!(
		Each.Dependency
			.Digest()
			.expect("a complete dependency has a digest")
			.Text()
			.len(),
		64
	);
}

/// Assert the revision digest is 64 hexadecimal characters.
#[test]
fn RevisionIsASixtyFourCharacterDigest() {
	let Each = Captured();

	let Text = Each
		.Revision
		.Digest()
		.expect("a complete revision has a digest")
		.Text();

	assert_eq!(Text.len(), 64);

	assert!(Text.chars().all(|Each| Each.is_ascii_hexdigit()));
}

/// Assert every domain digest is lower-case hexadecimal that parses back.
#[test]
fn EveryDomainDigestIsLowerCaseHexadecimal() {
	let Each = Captured();

	for Domain in [&Each.Revision, &Each.Dependency, &Each.Configuration] {
		let Text = Domain.Digest().expect("the domain was captured").Text();

		assert_eq!(Text, Text.to_lowercase());

		assert!(Digest::Type::Parse(Text).is_some());
	}
}

/// Assert the capture refuses when the caller states no configuration.
#[test]
fn AConfigurationTheCallerCannotStateIsRefused() {
	assert!(Capture::Fn(&InventoryOf(), |_| None).is_err());
}

/// Assert changing the profile and optimisation level moves the configuration
/// digest and fingerprint but not the revision.
#[test]
fn TheProfileMovesTheConfiguration() {
	let Release = Captured();

	let Debug = Capture::Fn(&InventoryOf(), |Name| {
		match Name {
			"PROFILE" => Some("debug".to_string()),

			"OPT_LEVEL" => Some("0".to_string()),

			_ => Environment(Name),
		}
	})
	.expect("the capture reads this package")
	.0;

	assert_ne!(Release.Configuration.Digest(), Debug.Configuration.Digest());

	assert_ne!(Fingerprint::Fn(&Release), Fingerprint::Fn(&Debug));

	assert_eq!(Release.Revision.Digest(), Debug.Revision.Digest());
}
