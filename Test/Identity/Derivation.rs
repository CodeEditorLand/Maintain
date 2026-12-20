//! # Maintain::Test::Identity::Derivation: the vectors another language must agree with
//!
//! ## Contract
//!
//! - `Canonical::Fn(Profile::Enum::Declared, <Case>)`: equals the canonical
//!   bytes recorded in `Fixture/Cases.json` for every case.
//! - `Fingerprint::Fn(<Case>)`: equals the recorded build key, is 64 lower-case
//!   hexadecimal characters, and is distinct per case.
//! - `MUST` move the key for every field and for coverage kind.
//! - `Render::Fn(<Projection>, <Record>, <Build>)`: produces the version,
//!   minimal, qualified, filesystem and JSON projections with the full key
//!   intact.
//!
//! ## Limits
//!
//! - Covers the schema-1 `Declared` contract only; schema-2 vectors under both
//!   profiles live in `Identity/Contract.rs`.
//! - Never writes the vector file, so it does not regenerate expectations.
//!
//! Test harness: the test functions share the `Cases`, `Address`, `Complete`
//! and `Record` fixtures and the vector structs.
//!
//! Because: the vectors were produced independently and a digest over a
//! hand-assembled string drifts silently; string equality has no margin.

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

/// Assert every case's `Declared` canonical bytes equal the recorded vector.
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

/// Assert every case's build key equals the recorded key and is 64
/// lower-case hexadecimal characters.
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

/// Assert the 8 published keys replay, including the exact minimal key.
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

/// Assert every pair of vector cases has a distinct build key.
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

/// Assert one record and its clone produce the same fingerprint.
#[test]
fn OneRecordOneKey() {
	let Identity = Record();

	assert_eq!(Fingerprint::Fn(&Identity), Fingerprint::Fn(&Identity.clone()));
}

/// Assert moving each of the seven fields changes the fingerprint.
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

/// Assert changing a domain from `Complete` to `Partial` changes the
/// fingerprint.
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

/// Assert the unresolved vector case reports `Unresolved` with no digest.
#[test]
fn UnresolvedCarriesNoDigest() {

	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Unresolved")
		.expect("the unresolved case");

	assert!(matches!(Each.Identity.Composition, Coverage::Enum::Unresolved));

	assert!(Each.Identity.Composition.Digest().is_none());
}

/// Assert the version projection uses the short build key prefix.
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

/// Assert the minimal projection is `product/short-key`.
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

/// Assert the qualified projection is the standard address path.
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

/// Assert the filesystem projection joins the address with hyphens.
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

/// Assert the JSON projection carries the full key and the record.
#[test]
fn JSONCarriesTheFullKeyAndTheRecord() {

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

/// Assert the JSON projection contains the full key and no `+Build.` short
/// form.
#[test]
fn ShortKeyNeverReplacesTheFullOne() {

	let Identity = Record();

	let Build = Fingerprint::Fn(&Identity);

	let Envelope =
		Render::Fn(Render::Projection::Enum::JSON, &Identity, &Build);

	assert!(Envelope.contains(Build.Text()));

	assert!(!Envelope.contains("+Build."));
}
