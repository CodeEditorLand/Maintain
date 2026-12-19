//! # Identity::Derivation: the vectors another language must agree with
//!
//! ## What this is
//!
//! The published identity vectors in `Fixture/Cases.json` replayed through the
//! crate: each case's canonical bytes, each case's full build key, and the
//! projections a console, a filename and a machine reader receive.
//!
//! ## Why it exists
//!
//! The vectors were produced by an independent implementation before this file
//! existed, and the shell reproduced one of them byte for byte. A digest over a
//! hand-assembled string drifts silently - both sides still produce 64
//! characters - so the only useful assertion is the one a second language can
//! also make. An independent implementation reads the same file; this test is
//! the Rust side of that agreement, not a private unit test that happens to
//! agree with itself.
//!
//! The file states schema 1, and schema 1 is the frozen contract: the
//! `Declared` profile under the `Land.Identity.*.v1` domains. This file never
//! writes the vectors, so a change in the derivation fails the test instead of
//! editing the answer.
//!
//! ## What it refuses
//!
//! - A regenerated expectation: nothing here writes the vector file, so a
//!   change in the derivation fails the test instead of editing the answer.
//! - A count of cases: every case is replayed, and a case added to the file is
//!   a case this test runs.
//! - A tolerance: the comparison is string equality on the canonical bytes and
//!   on the key, because a fingerprint has no margin.
//! - A second profile: these vectors are the `Declared` contract, and the
//!   schema-2 vectors under both profiles live in `Fixture/Cases-v2.json`.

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

use serde::Deserialize;
use Maintain::Identity::{
	Canonical,
	Coverage,
	Digest,
	Domain,
	Fingerprint,
	Profile,
	Render,
	Schema,
};

/// One vector case as the file states it.
#[derive(Deserialize)]
struct Case {
	/// The case's name, used only in a failure message.
	Name:String,

	/// The record the case is derived from.
	Identity:Maintain::Identity::Struct,

	/// The canonical bytes the record must produce.
	Canonical:String,

	/// The full build key the canonical bytes must produce.
	Build:Digest::Type,
}

/// The vector file, of which only the cases are read.
#[derive(Deserialize)]
struct Vector {
	/// Every case in the file, in file order.
	Cases:Vec<Case>,
}

/// Every case in the published vector file.
fn Cases() -> Vec<Case> {
	serde_json::from_str::<Vector>(include_str!("Fixture/Cases.json"))
		.expect("the vector file parses")
		.Cases
}

/// The axes a name needs, as the standard spells them.
fn Address() -> Render::Address::Struct {
	Render::Address::Struct {
		ArtifactRole:"Executable".to_string(),

		Edition:"Native".to_string(),

		Evaluation:"Candidate".to_string(),

		Form:"CLI".to_string(),

		Target:"aarch64-apple-darwin".to_string(),
	}
}

/// One domain, complete, with a digest that is unique to its label.
fn Complete(Label:&str) -> Coverage::Enum {
	let mut Text =
		Label.bytes().map(|Each| format!("{Each:02x}")).collect::<String>();

	Text.push_str(&"0".repeat(64 - Text.len()));

	Coverage::Enum::Complete(
		Digest::Type::Parse(&Text)
			.expect("the label's digest is 64 characters"),
	)
}

/// A record built from scratch, so a test can move one field at a time.
fn Record() -> Maintain::Identity::Struct {
	Maintain::Identity::Struct {
		Composition:Complete("composition"),

		Configuration:Complete("configuration"),

		Dependency:Complete("dependency"),

		Product:"Maintain".to_string(),

		Revision:Complete("revision"),

		Schema:Schema::Type::Current,

		Version:"0.0.1".to_string(),
	}
}

#[test]
fn CanonicalIsTheVectorBytes() {
	for Each in Cases() {
		assert_eq!(
			Canonical::Fn(Profile::Enum::Declared, &Each.Identity),
			Each.Canonical,
			"canonical bytes of {}",
			Each.Name
		);
	}
}

#[test]
fn BuildIsTheVectorKey() {
	for Each in Cases() {
		let Key = Fingerprint::Fn(&Each.Identity);

		assert_eq!(Key, Each.Build, "build key of {}", Each.Name);

		assert_eq!(Key.Text().len(), 64, "build key width of {}", Each.Name);

		assert!(
			Key.Text().chars().all(|Each| {
				Each.is_ascii_hexdigit() && !Each.is_ascii_uppercase()
			}),
			"build key of {} is lowercase hexadecimal",
			Each.Name
		);
	}
}

#[test]
fn TheIdentityProfileProducesTheEightPublishedKeys() {
	let Cases = Cases();

	assert_eq!(Cases.len(), 8, "the published vector count");

	let Minimal = Cases
		.iter()
		.find(|Each| Each.Name == "Minimal")
		.expect("the minimal case");

	assert_eq!(
		Minimal.Build.Text(),
		"957d875d139f5a5a6a78ae140d69ed7aac447516aeb6ed5465ae78d422b81020"
	);

	for Each in &Cases {
		assert_eq!(Fingerprint::Fn(&Each.Identity), Each.Build);
	}
}

#[test]
fn EveryCaseIsADistinctBuild() {
	let Cases = Cases();

	for (Index, Each) in Cases.iter().enumerate() {
		for Other in &Cases[Index + 1..] {
			assert_ne!(
				Each.Build, Other.Build,
				"{} and {} are different builds",
				Each.Name, Other.Name
			);
		}
	}
}

#[test]
fn OneRecordOneKey() {
	let Identity = Record();

	assert_eq!(Fingerprint::Fn(&Identity), Fingerprint::Fn(&Identity.clone()));
}

#[test]
fn EveryFieldMovesTheKey() {
	let Base = Record();

	let Key = Fingerprint::Fn(&Base);

	let Mutations:[(&str, Maintain::Identity::Struct); 7] = [
		(
			"Schema",
			Maintain::Identity::Struct {
				Schema:Schema::Type::Fn(1).expect("schema 1 is defined"),
				..Base.clone()
			},
		),
		(
			"Product",
			Maintain::Identity::Struct {
				Product:"FIDDEE".to_string(),
				..Base.clone()
			},
		),
		(
			"Version",
			Maintain::Identity::Struct {
				Version:"0.0.2".to_string(),
				..Base.clone()
			},
		),
		(
			"Revision",
			Maintain::Identity::Struct {
				Revision:Complete("revision-moved"),
				..Base.clone()
			},
		),
		(
			"Dependency",
			Maintain::Identity::Struct {
				Dependency:Complete("dependency-moved"),
				..Base.clone()
			},
		),
		(
			"Composition",
			Maintain::Identity::Struct {
				Composition:Complete("composition-moved"),
				..Base.clone()
			},
		),
		(
			"Configuration",
			Maintain::Identity::Struct {
				Configuration:Complete("configuration-moved"),
				..Base.clone()
			},
		),
	];

	for (Field, Each) in Mutations {
		assert_ne!(Fingerprint::Fn(&Each), Key, "{} is in the key", Field);
	}
}

#[test]
fn CoverageIsInTheKey() {
	let Base = Record();

	let Partial = Maintain::Identity::Struct {
		Configuration:Coverage::Enum::Partial(
			Base.Configuration
				.Digest()
				.expect("a complete configuration carries a digest")
				.clone(),
		),
		..Base.clone()
	};

	assert_ne!(Fingerprint::Fn(&Partial), Fingerprint::Fn(&Base));
}

#[test]
fn UnresolvedCarriesNoDigest() {
	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Unresolved")
		.expect("the unresolved case");

	assert!(matches!(Each.Identity.Composition, Coverage::Enum::Unresolved));

	assert!(Each.Identity.Composition.Digest().is_none());
}

#[test]
fn VersionIsAShortProjection() {
	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Minimal")
		.expect("the minimal case");

	let Rendered = Render::Fn(
		Render::Projection::Enum::Version,
		&Each.Identity,
		&Each.Build,
	);

	assert_eq!(Rendered, "0.0.1+Build.957d875d139f");

	assert!(Each.Build.Text().starts_with("957d875d139f"));
}

#[test]
fn MinimalIsTheProductAndTheShortKey() {
	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Minimal")
		.expect("the minimal case");

	assert_eq!(
		Render::Fn(
			Render::Projection::Enum::Minimal,
			&Each.Identity,
			&Each.Build
		),
		"Maintain/957d875d139f"
	);
}

#[test]
fn QualifiedIsTheStandardAddress() {
	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Minimal")
		.expect("the minimal case");

	assert_eq!(
		Render::Fn(
			Render::Projection::Enum::Qualified(Address()),
			&Each.Identity,
			&Each.Build
		),
		"Maintain/CLI/Native/Candidate/0.0.1/aarch64-apple-darwin/Executable/\
		 957d875d139f"
	);
}

#[test]
fn FilesystemJoinsTheAddress() {
	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Minimal")
		.expect("the minimal case");

	assert_eq!(
		Render::Fn(
			Render::Projection::Enum::Filesystem(Address()),
			&Each.Identity,
			&Each.Build
		),
		"Maintain-CLI-Native-Candidate-0.0.\
		 1-aarch64-apple-darwin-Executable-957d875d139f"
	);
}

#[test]
fn JsonCarriesTheFullKeyAndTheRecord() {
	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Minimal")
		.expect("the minimal case");

	let Rendered =
		Render::Fn(Render::Projection::Enum::JSON, &Each.Identity, &Each.Build);

	let Parsed:serde_json::Value =
		serde_json::from_str(&Rendered).expect("the envelope parses");

	assert_eq!(
		Parsed["Build"],
		serde_json::Value::String(Each.Build.Text().to_string())
	);

	assert_eq!(
		Parsed["Identity"],
		serde_json::from_str::<serde_json::Value>(&Each.Canonical)
			.expect("the canonical parses")
	);
}

#[test]
fn ShortKeyNeverReplacesTheFullOne() {
	let Identity = Record();

	let Build = Fingerprint::Fn(&Identity);

	let Envelope =
		Render::Fn(Render::Projection::Enum::JSON, &Identity, &Build);

	assert!(Envelope.contains(Build.Text()));

	assert!(!Envelope.contains("+Build."));
}
