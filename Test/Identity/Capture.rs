//! # Identity::Capture: the record the real tree produces
//!
//! ## What this is
//!
//! The capture run twice against this checkout, with the configuration stated
//! by the test instead of by Cargo, and the assertions that its record is
//! stable, that it names the product and version Cargo states, that every
//! domain the capture cannot establish says so instead of pretending, and that
//! the readable evidence behind each digest comes back with it.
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
//! - A discarded value: the evidence is asserted, so a capture that hashed the
//!   configuration and dropped it fails here.

#![allow(non_snake_case)]

use Maintain::Identity::{
	Capture,
	Coverage,
	Digest,
	Fingerprint,
	Profile,
	Schema,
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
	let (Record, Inventory, _) =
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

	assert!(Record.Revision.Digest().is_some());
}

#[test]
fn TheEvidenceIsReturned() {
	let (Record, Inventory, Evidence) =
		Capture::Fn(Environment).expect("the capture reads this package");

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

#[test]
fn TheEnvironmentNamesAreOneList() {
	let Asked = std::cell::RefCell::new(Vec::new());

	let _ = Maintain::Identity::Configuration::Read::Fn(
		Schema::Type::CURRENT,
		Profile::Enum::Declared,
		|Name| {
			Asked.borrow_mut().push(Name.to_string());

			match Name {
				"CARGO_ENCODED_RUSTFLAGS" => None,

				_ => Some("stated".to_string()),
			}
		},
	);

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

	assert_eq!(First.Revision.Digest(), Second.Revision.Digest());

	assert_eq!(First.Dependency.Digest(), Second.Dependency.Digest());

	assert_eq!(First.Configuration.Digest(), Second.Configuration.Digest());

	assert_eq!(Fingerprint::Fn(&First), Fingerprint::Fn(&Second));
}

#[test]
fn ProductAndVersionComeFromCargo() {
	let Each = Captured();

	assert_eq!(Each.Schema, Schema::Type::CURRENT);

	assert_eq!(Each.Product, "Maintain");

	assert_eq!(Each.Version, "0.0.1");
}

#[test]
fn CompositionIsUnresolved() {
	let Each = Captured();

	assert!(matches!(Each.Composition, Coverage::Enum::Unresolved));

	assert!(Each.Composition.Digest().is_none());
}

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

#[test]
fn EveryDomainDigestIsLowerCaseHexadecimal() {
	let Each = Captured();

	for Domain in [&Each.Revision, &Each.Dependency, &Each.Configuration] {
		let Text = Domain.Digest().expect("the domain was captured").Text();

		assert_eq!(Text, Text.to_lowercase());

		assert!(Digest::Type::Parse(Text).is_some());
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

	assert_ne!(Release.Configuration.Digest(), Debug.Configuration.Digest());

	assert_ne!(Fingerprint::Fn(&Release), Fingerprint::Fn(&Debug));

	assert_eq!(Release.Revision.Digest(), Debug.Revision.Digest());
}
