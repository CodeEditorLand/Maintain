//! # Identity::Contract: the types refuse what the vectors cannot show
//!
//! ## What this is
//!
//! The type-level contract behind the vectors: a digest that cannot hold a
//! non-digest, a coverage that cannot be completed without one, a schema that
//! cannot hold an undefined version, a profile that names the namespace it
//! seals under, and the schema-2 vectors replayed under both profiles - plus
//! the recorded sorted vectors the Sorted profile must reproduce.
//!
//! ## Why it exists
//!
//! The v1 vectors prove the derivation; they cannot prove that an invalid
//! record is unconstructible, because they only contain valid ones. The audit
//! found the opposite: `{ Digest: "", Coverage: Complete }` and
//! `{ Digest: "not-a-digest", Coverage: Complete }` both compiled while the doc
//! comment said they were refused. These tests make the refusal a fact of the
//! code and of the decoding boundary.
//!
//! The schema-2 vectors were produced by an independent implementation,
//! reproduced byte for byte by `shasum -a 256` in the shell, and only then
//! replayed here - the same three-implementation discipline the v1 vectors
//! used. The recorded sorted vectors are replayed through the Sorted profile's
//! own canonicalisation and separator.
//!
//! ## What it refuses
//!
//! - A regenerated expectation: nothing here writes either vector file.
//! - A doc-comment refusal: every claim below is an assertion, not a sentence.
//! - A guessed profile: the sorted vectors are the recorded digests, and the
//!   test compares against them rather than against a value it just produced.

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
	Schema,
};

/// One schema-2 case as the file states it.
#[derive(Deserialize)]
struct Case {
	/// The case's name, used only in a failure message.
	Name:String,

	/// The record the case is derived from.
	Identity:Maintain::Identity::Struct,

	/// The canonical bytes under each profile.
	Canonical:Text,

	/// The full build key under each profile.
	Build:Key,
}

/// One pair of canonical byte strings.
#[derive(Deserialize)]
struct Text {
	/// The `Declared` profile's bytes.
	Declared:String,

	/// The `Sorted` profile's bytes.
	Sorted:String,
}

/// One pair of build keys.
#[derive(Deserialize)]
struct Key {
	/// The `Declared` profile's key.
	Declared:Digest::Type,

	/// The `Sorted` profile's key.
	Sorted:Digest::Type,
}

/// The schema-2 vector file.
#[derive(Deserialize)]
struct Vector {
	/// Every schema-2 case.
	Cases:Vec<Case>,

	/// The recorded sorted vectors.
	Sorted:Recorded,
}

/// The recorded sorted vectors.
#[derive(Deserialize)]
struct Recorded {
	/// Every recorded vector.
	Vectors:Vec<Contract>,
}

/// One recorded foreign contract.
#[derive(Deserialize)]
struct Contract {
	/// The vector's name, used only in a failure message.
	Name:String,

	/// The domain string the recorded vector seals under.
	Domain:String,

	/// The value, already in the form the recorded functions leave it.
	Value:serde_json::Value,

	/// The recorded digest.
	Digest:Digest::Type,
}

/// The schema-2 vector file.
fn Vectors() -> Vector {
	serde_json::from_str::<Vector>(include_str!("Fixture/Cases-v2.json"))
		.expect("the schema-2 vector file parses")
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

/// A schema-2 record, so a test can seal one record under two profiles.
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
fn DigestRejectsWhatIsNotADigest() {
	assert!(Digest::Type::Parse("").is_none());

	assert!(Digest::Type::Parse("XYZ").is_none());

	assert!(Digest::Type::Parse(&"a".repeat(63)).is_none());

	assert!(Digest::Type::Parse(&"a".repeat(65)).is_none());

	assert!(Digest::Type::Parse(&"A".repeat(64)).is_none());

	assert!(Digest::Type::Parse("not-a-digest").is_none());

	let Text =
		"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36";

	let Each = Digest::Type::Parse(Text).expect("the published digest parses");

	assert_eq!(Each.Text(), Text);
}

#[test]
fn DigestIsValidatedAtTheDecodingBoundary() {
	assert!(serde_json::from_str::<Digest::Type>("\"\"").is_err());

	assert!(
		serde_json::from_str::<Digest::Type>(&format!(
			"\"{}\"",
			"a".repeat(63)
		))
		.is_err()
	);

	assert!(serde_json::from_str::<Digest::Type>("\"not-a-digest\"").is_err());

	assert!(
		serde_json::from_str::<Digest::Type>(
			"\"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36\""
		)
		.is_ok()
	);
}

#[test]
fn CoverageCannotBeCompletedWithoutADigest() {
	for Each in [
		r#"{"Digest":"","Coverage":"Complete"}"#,
		r#"{"Digest":"","Coverage":"Partial"}"#,
		r#"{"Digest":"not-a-digest","Coverage":"Complete"}"#,
		r#"{"Digest":"XYZ","Coverage":"Partial"}"#,
		r#"{"Digest":"","Coverage":"Maybe"}"#,
	] {
		assert!(
			serde_json::from_str::<Coverage::Enum>(Each).is_err(),
			"{Each} is refused"
		);
	}

	for Each in [
		r#"{"Digest":"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36","Coverage":"Unresolved"}"#,
		r#"{"Digest":"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36","Coverage":"NotApplicable"}"#,
	] {
		assert!(
			serde_json::from_str::<Coverage::Enum>(Each).is_err(),
			"{Each} is refused"
		);
	}

	let Complete = serde_json::from_str::<Coverage::Enum>(
		r#"{"Digest":"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36","Coverage":"Complete"}"#,
	)
	.expect("a complete coverage with a digest parses");

	assert!(Complete.Digest().is_some());

	for Each in [
		r#"{"Digest":"","Coverage":"Unresolved"}"#,
		r#"{"Digest":"","Coverage":"NotApplicable"}"#,
	] {
		assert!(
			serde_json::from_str::<Coverage::Enum>(Each).is_ok(),
			"{Each} parses"
		);
	}
}

#[test]
fn CoverageSerialisesAsThePublishedDomainObject() {
	let Text =
		"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36";

	let Complete = Coverage::Enum::Complete(
		Digest::Type::Parse(Text).expect("the published digest parses"),
	);

	assert_eq!(
		serde_json::to_string(&Complete).expect("the coverage serialises"),
		format!(r#"{{"Digest":"{Text}","Coverage":"Complete"}}"#)
	);

	assert_eq!(
		serde_json::to_string(&Coverage::Enum::Unresolved)
			.expect("the coverage serialises"),
		r#"{"Digest":"","Coverage":"Unresolved"}"#
	);
}

#[test]
fn SchemaRejectsWhatIsNotASchema() {
	assert!(Schema::Type::Fn(0).is_none());

	assert!(Schema::Type::Fn(3).is_none());

	assert!(Schema::Type::Fn(1).is_some());

	assert!(Schema::Type::Fn(2).is_some());

	assert!(serde_json::from_str::<Schema::Type>("0").is_err());

	assert!(serde_json::from_str::<Schema::Type>("3").is_err());

	assert_eq!(
		serde_json::from_str::<Schema::Type>("2").expect("schema 2 is defined"),
		Schema::Type::Current
	);
}

#[test]
fn TheNamespaceNamesTheSchemaAndTheProfile() {
	let First = Schema::Type::Fn(1).expect("schema 1 is defined");

	let Second = Schema::Type::Current;

	assert_eq!(
		Domain::Name::Fn(
			Domain::Question::Enum::Build,
			&First,
			Profile::Enum::Declared
		)
		.Text(),
		"Land.Identity.Build.v1"
	);

	assert_eq!(
		Domain::Name::Fn(
			Domain::Question::Enum::Build,
			&Second,
			Profile::Enum::Declared
		)
		.Text(),
		"Land.Identity.Build.v2.Declared"
	);

	assert_eq!(
		Domain::Name::Fn(
			Domain::Question::Enum::Build,
			&Second,
			Profile::Enum::Sorted
		)
		.Text(),
		"Land.Identity.Build.v2.Sorted"
	);
}

#[test]
fn AProfileChangesTheKeyOfOneRecord() {
	let Identity = Record();

	let Default = Fingerprint::Fn(&Identity);

	let Named = Fingerprint::Under::Fn(Profile::Enum::Declared, &Identity);

	let Other = Fingerprint::Under::Fn(Profile::Enum::Sorted, &Identity);

	assert_eq!(Default, Named);

	assert_ne!(Named, Other);

	assert_eq!(Named.Text().len(), 64);

	assert_eq!(Other.Text().len(), 64);
}

#[test]
fn TheSchemaTwoVectorsReplay() {
	let Vectors = Vectors();

	assert_eq!(Vectors.Cases.len(), 8, "the schema-2 vector count");

	for Each in Vectors.Cases {
		assert_eq!(
			Canonical::Fn(Profile::Enum::Declared, &Each.Identity),
			Each.Canonical.Declared,
			"Identity canonical bytes of {}",
			Each.Name
		);

		assert_eq!(
			Canonical::Fn(Profile::Enum::Sorted, &Each.Identity),
			Each.Canonical.Sorted,
			"Sorted canonical bytes of {}",
			Each.Name
		);

		assert_eq!(
			Fingerprint::Under::Fn(Profile::Enum::Declared, &Each.Identity),
			Each.Build.Declared,
			"Identity key of {}",
			Each.Name
		);

		assert_eq!(
			Fingerprint::Under::Fn(Profile::Enum::Sorted, &Each.Identity),
			Each.Build.Sorted,
			"Sorted key of {}",
			Each.Name
		);
	}
}

#[test]
fn TheSortedProfileReproducesTheRecordedVectors() {
	let Vectors = Vectors();

	assert_eq!(Vectors.Sorted.Vectors.len(), 3, "the recorded sorted vectors");

	for Each in Vectors.Sorted.Vectors {
		let Observed = Profile::Enum::Sorted
			.Contract(&Each.Domain, &Each.Value)
			.expect("the recorded value is canonical");

		assert_eq!(Observed, Each.Digest, "the recorded {} digest", Each.Name);
	}
}
