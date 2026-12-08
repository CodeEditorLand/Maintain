//! # Identity::Capture: the record the real tree produces
//!
//! ## What this is
//!
//! The capture run twice against this checkout, with the configuration stated
//! by the test instead of by Cargo, and the assertions that its record is
//! stable, that it names the product and version Cargo states, and that every
//! domain the capture cannot establish says so instead of pretending.
//!
//! ## Why it exists
//!
//! The vectors prove the derivation; this proves the reading. A capture that
//! returned a different record on a second call, or that reported `Complete`
//! for a domain nothing observed, would pass every vector and still be wrong
//! about the only build anyone runs. The environment is supplied here because a
//! test process is not a build script, and Cargo sets `TARGET` and `PROFILE`
//! for the script only.
//!
//! ## What it refuses
//!
//! - A skipped run outside a repository: the capture degrades a domain to
//!   `Unresolved`, so the assertion is about the record, not about the machine.
//! - A pinned commit: the tree is committed to by other work, so the test
//!   asserts the shape of a digest rather than its value.
//! - A silent gap: `Composition` must be `Unresolved` while nothing selects
//!   providers, and the configuration must admit its partial coverage.

#![allow(non_snake_case)]

use Maintain::Identity::{Capture, Coverage, Fingerprint, Struct};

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

/// The record this checkout produces.
fn Captured() -> Struct {
	Capture::Fn(Environment).expect("the capture reads this package").0
}

#[test]
fn SnapshotReadsThisCheckout() {
	match Maintain::Identity::Snapshot::Fn() {
		Ok(_) => {},

		Err(Each) => panic!("the snapshot refused: {Each:?}"),
	}
}

#[test]
fn TheInventoryDeclaresWhatTheCaptureReads() {
	let (Record, Inventory) =
		Capture::Fn(Environment).expect("the capture reads this package");

	let Lines = Maintain::Identity::Inventory::Directive::Fn(&Inventory);

	assert!(Inventory.Files.iter().any(|Each| Each.ends_with("Cargo.lock")));

	assert!(Inventory.Directories.iter().any(|Each| Each == "Source"));

	assert!(!Inventory.References.is_empty());

	assert!(Lines.iter().any(|Each| Each == "cargo:rerun-if-changed=Source"));

	assert!(Lines.iter().any(|Each| {
		Each.contains("Cargo.lock")
			&& Each.starts_with("cargo:rerun-if-changed=")
	}));

	assert!(
		Lines.iter().any(|Each| Each == "cargo:rerun-if-env-changed=TARGET")
	);

	assert!(!Record.Revision.Digest.is_empty());
}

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

	assert_eq!(Maintain::Identity::Fingerprint::Fn(&Record), Build);

	assert_eq!(
		Maintain::CLI::Version::Identity,
		format!("{}+Build.{}", Record.Version, &Build[..12])
	);
}

#[test]
fn TheEnvironmentNamesAreOneList() {
	let Asked = std::cell::RefCell::new(Vec::new());

	let _ = Maintain::Identity::Configuration::Read::Fn(|Name| {
		Asked.borrow_mut().push(Name.to_string());

		match Name {
			"CARGO_ENCODED_RUSTFLAGS" => None,

			_ => Some("stated".to_string()),
		}
	});

	let Names:Vec<String> = Maintain::Identity::Configuration::Read::Names
		.iter()
		.map(|Each| Each.to_string())
		.collect();

	for Each in Asked.into_inner() {
		assert!(
			Names.contains(&Each),
			"the reader asked for {Each}, which the inventory does not declare"
		);
	}
}

#[test]
fn CaptureIsStable() {
	let First = Captured();

	let Second = Captured();

	assert_eq!(First.Revision.Digest, Second.Revision.Digest);

	assert_eq!(First.Dependency.Digest, Second.Dependency.Digest);

	assert_eq!(First.Configuration.Digest, Second.Configuration.Digest);

	assert_eq!(Fingerprint::Fn(&First), Fingerprint::Fn(&Second));
}

#[test]
fn ProductAndVersionComeFromCargo() {
	let Each = Captured();

	assert_eq!(Each.Schema, 1);

	assert_eq!(Each.Product, "Maintain");

	assert_eq!(Each.Version, "0.0.1");
}

#[test]
fn CompositionIsUnresolved() {
	let Each = Captured();

	assert_eq!(Each.Composition.Coverage, Coverage::Enum::Unresolved);

	assert!(Each.Composition.Digest.is_empty());
}

#[test]
fn ConfigurationAdmitsItsGaps() {
	let Each = Captured();

	assert_eq!(Each.Configuration.Coverage, Coverage::Enum::Partial);

	assert_eq!(Each.Configuration.Digest.len(), 64);
}

#[test]
fn DependencyIsTheLockfile() {
	let Each = Captured();

	assert_eq!(Each.Dependency.Coverage, Coverage::Enum::Complete);

	assert_eq!(Each.Dependency.Digest.len(), 64);
}

#[test]
fn RevisionIsASixtyFourCharacterDigest() {
	let Each = Captured();

	assert_eq!(Each.Revision.Digest.len(), 64);

	assert!(Each.Revision.Digest.chars().all(|Each| Each.is_ascii_hexdigit()));
}

#[test]
fn EveryDomainDigestIsLowerCaseHexadecimal() {
	let Each = Captured();

	for Domain in [&Each.Revision, &Each.Dependency, &Each.Configuration] {
		assert!(Domain.Digest.chars().all(|Each| !Each.is_ascii_uppercase()));
	}
}

#[test]
fn AConfigurationTheCallerCannotStateIsRefused() {
	assert!(Capture::Fn(|_| None).is_err());
}

#[test]
fn TheProfileMovesTheConfiguration() {
	let Release = Captured();

	let Debug = Capture::Fn(|Name| {
		match Name {
			"PROFILE" => Some("debug".to_string()),

			"OPT_LEVEL" => Some("0".to_string()),

			_ => Environment(Name),
		}
	})
	.expect("the capture reads this package")
	.0;

	assert_ne!(Release.Configuration.Digest, Debug.Configuration.Digest);

	assert_ne!(Fingerprint::Fn(&Release), Fingerprint::Fn(&Debug));

	assert_eq!(Release.Revision.Digest, Debug.Revision.Digest);
}
