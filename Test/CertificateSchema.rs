//! # LibraryMaintain::Test::CertificateSchema: one canonical certificate schema across domains
//!
//! ## Contract
//!
//! - `Canonical_Certificate_Serialization_Is_Stable`:
//!   `Hosted::Certificate::JSON` emits `Land.Certificate/1` with the fixed
//!   field order, two-space pretty JSON, a trailing newline and no timestamps;
//!   parsing round-trips exactly.
//! - `Verify_Accepts_Folded_Key_And_Rejects_Tampering`: the verifier accepts a
//!   certificate whose `Key` is `Fold_Key(Input, Dependencies)` and reports
//!   `KeyMismatch`, `Schema`, `DependenciesOrder` and `InvalidDigest` for
//!   tampered rows.
//! - `Fresh_Detects_Stale_Inputs_And_Drifted_Outputs`: file rows detect
//!   `StaleInput`, `DriftedOutput` and `MissingOutput` against a temp root.
//! - `Committed_Domain_Certificates_Share_One_Schema`: the checked-in FactKeys,
//!   KnowledgeDCE and Tauri certificates all parse to the same canonical type
//!   with the same schema/machine tag and verify structurally.
//! - `Engine_Stamps_Canonical_Provenance_Across_Domains`: one `Machine` derives
//!   a nested domain pair; each certificate is canonical, the predecessor is
//!   folded into the caller key, and the real FactKeys derivation's engine
//!   certificate equals the checked-in certificate.
//! - `MUST` not write the repository; the stale-detection test writes only
//!   under a unique temp directory and removes it.
//!
//! ## Limits
//!
//! - `Fresh` on KnowledgeDCE/Tauri is not asserted here because those
//!   certificates cover generated inputs that other generators rewrite; the
//!   domain freshness tests own that comparison.
//! - Builds/tests are not run in this pass; these are authored tests.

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

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use Hosted::{
	Certificate::{DigestRow, Invariant, Stage},
	Derivation::{
		Certificate,
		Context,
		Dependency,
		Domain,
		Error,
		Fingerprint,
		Key,
		Machine,
		Severity,
	},
};

fn Repo_Root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.ancestors()
		.find(|Each| Each.join("pnpm-workspace.yaml").is_file())
		.expect("workspace root above the Maintain manifest")
		.to_path_buf()
}

fn Sample_Certificate() -> Certificate {
	let Input = Key::Of(&[b"sample-input"]);

	let Dependencies = vec![Dependency {
		Domain:String::from("Sample.Upstream"),
		Version:String::from("1"),
		Input:Key::Of(&[b"upstream-input"]),
		Key:Key::Of(&[b"upstream-key"]),
	}];

	let Key_Final = Machine::Fold_Key(&Input, &Dependencies);

	let mut Metadata = BTreeMap::new();

	Metadata.insert(
		String::from("OutputSchema"),
		serde_json::Value::String(String::from("Sample/1")),
	);

	Certificate {
		Schema:Hosted::Certificate::Schema.to_string(),
		Machine:Hosted::Derivation::MachineVersion.to_string(),
		Domain:String::from("Sample.Domain"),
		Generator:String::from("Sample Generator"),
		Version:String::from("1"),
		Input,
		Key:Key_Final,
		Dependencies,
		Stages:vec![Stage {
			Name:String::from("ingest"),
			Key:Key::Of(&[b"stage-key"]),
			Digest:Hosted::Digest::Bytes::Fn(b"stage-digest"),
		}],
		Inputs:vec![DigestRow::From_Bytes("src/input.txt", "File", b"input")],
		Outputs:vec![
			DigestRow::From_Bytes("out/result.txt", "File", b"result")
				.With_Policy("CheckedIn"),
		],

		Findings:vec![Hosted::Derivation::Finding::New(
			"Sample.Domain",

			Severity::Note,

			"SampleNote",

			"sample finding",

			Some("out/result.txt"),
		)],

		Invariants:vec![Invariant {
			ID:String::from("sample-invariant"),

			Ok:true,

			Detail:String::from("holds"),
		}],

		Regen:String::from("cargo run -q -p Maintain -- Sample"),

		Policy:String::from("CheckedIn"),

		Metadata,
	}
}

#[test]
fn Canonical_Certificate_Serialization_Is_Stable() {

	let Cert = Sample_Certificate();

	let Text =
		Hosted::Certificate::JSON(&Cert).expect("certificate serialises");

	assert!(Text.ends_with("}\n"), "trailing newline");

	assert!(
		Text.starts_with(
			"{\n  \"Schema\": \"Land.Certificate/1\",\n  \"Machine\": \
			 \"land-derivation/1\",\n  \"Domain\": \"Sample.Domain\",\n  \
			 \"Generator\": \"Sample Generator\",\n"
		),

		"canonical header: {}",

		&Text[..Text.len().min(240)]
	);

	let Fields = [
		"\"Schema\"",

		"\"Machine\"",

		"\"Domain\"",

		"\"Generator\"",

		"\"Version\"",

		"\"Input\"",

		"\"Key\"",

		"\"Dependencies\"",

		"\"Stages\"",

		"\"Inputs\"",

		"\"Outputs\"",

		"\"Findings\"",

		"\"Invariants\"",

		"\"Regen\"",

		"\"Policy\"",

		"\"Metadata\"",
	];

	let mut At = 0usize;

	for Field in Fields {
		let Found = Text[At..]
			.find(&format!("\n  {Field}:"))
			.unwrap_or_else(|| panic!("field {Field} missing or out of order"));

		At += Found + 1;
	}

	for Forbidden in ["Time", "Timestamp", "GeneratedAt", "DateTime"] {
		assert!(
			!Text.contains(Forbidden),

			"certificate must be timestamp-free ({Forbidden})"
		);
	}

	let Parsed = Hosted::Certificate::Parse(&Text).expect("parses back");

	assert_eq!(Parsed, Cert);

	assert_eq!(
		Hosted::Certificate::JSON(&Parsed).expect("re-serialises"),

		Text,

		"serialisation is byte-stable"
	);

	assert!(Hosted::Certificate::Verify(&Cert).is_empty());
}

#[test]
fn Verify_Accepts_Folded_Key_And_Rejects_Tampering() {

	let Cert = Sample_Certificate();

	assert!(
		Hosted::Certificate::Verify(&Cert).is_empty(),

		"fresh sample verifies: {:?}",

		Hosted::Certificate::Verify(&Cert)
	);

	let mut Wrong_Key = Cert.clone();

	Wrong_Key.Key = Key::Of(&[b"not-the-fold"]);

	let Codes:Vec<String> = Hosted::Certificate::Verify(&Wrong_Key)
		.into_iter()
		.map(|Each| Each.Code)
		.collect();

	assert!(Codes.contains(&String::from("KeyMismatch")), "{Codes:?}");

	let mut Wrong_Schema = Cert.clone();

	Wrong_Schema.Schema = String::from("Land.Certificate/0");

	let Codes:Vec<String> = Hosted::Certificate::Verify(&Wrong_Schema)
		.into_iter()
		.map(|Each| Each.Code)
		.collect();

	assert!(Codes.contains(&String::from("Schema")), "{Codes:?}");

	let mut Unsorted = Cert.clone();

	Unsorted.Dependencies.insert(
		0,

		Dependency {
			Domain:String::from("Z.Later"),
			Version:String::from("1"),
			Input:Key::Of(&[b"z-in"]),
			Key:Key::Of(&[b"z-key"]),
		},
	);

	let Codes:Vec<String> = Hosted::Certificate::Verify(&Unsorted)
		.into_iter()
		.map(|Each| Each.Code)
		.collect();

	assert!(Codes.contains(&String::from("DependenciesOrder")), "{Codes:?}");

	let mut Bad_Digest = Cert.clone();

	Bad_Digest.Outputs[0].SHA256 = String::from("not-a-digest");

	let Codes:Vec<String> = Hosted::Certificate::Verify(&Bad_Digest)
		.into_iter()
		.map(|Each| Each.Code)
		.collect();

	assert!(Codes.contains(&String::from("InvalidDigest")), "{Codes:?}");
}

#[test]
fn Fresh_Detects_Stale_Inputs_And_Drifted_Outputs() {

	let Dir = std::env::temp_dir()
		.join(format!("land-certificate-schema-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Dir);

	std::fs::create_dir_all(Dir.join("src")).expect("creates src");

	std::fs::create_dir_all(Dir.join("out")).expect("creates out");

	std::fs::write(Dir.join("src/input.txt"), "input").expect("writes input");

	std::fs::write(Dir.join("out/result.txt"), "result")
		.expect("writes output");

	let Input_Row =
		DigestRow::From_File(&Dir, "src/input.txt").expect("input row");

	let Output_Row = DigestRow::From_File(&Dir, "out/result.txt")
		.expect("output row")
		.With_Policy("CheckedIn");

	let Base = Key::Of(&[b"fresh-input"]);

	let Cert = Certificate {
		Schema:Hosted::Certificate::Schema.to_string(),

		Machine:Hosted::Derivation::MachineVersion.to_string(),

		Domain:String::from("Sample.Fresh"),

		Generator:String::from("Sample Fresh"),

		Version:String::from("1"),

		Input:Base.clone(),

		Key:Base,

		Dependencies:Vec::new(),

		Stages:Vec::new(),

		Inputs:vec![Input_Row],

		Outputs:vec![Output_Row],

		Findings:Vec::new(),

		Invariants:Vec::new(),

		Regen:String::from("cargo run -q -p Maintain -- Sample"),

		Policy:String::from("CheckedIn"),

		Metadata:BTreeMap::new(),
	};

	assert!(Hosted::Certificate::Verify(&Cert).is_empty());

	assert!(
		Hosted::Certificate::Fresh(&Cert, &Dir).is_empty(),

		"fresh rows match disk: {:?}",

		Hosted::Certificate::Fresh(&Cert, &Dir)
	);

	std::fs::write(Dir.join("src/input.txt"), "changed input")
		.expect("tampers input");

	let Codes:Vec<String> = Hosted::Certificate::Fresh(&Cert, &Dir)
		.into_iter()
		.map(|Each| Each.Code)
		.collect();

	assert_eq!(Codes, vec![String::from("StaleInput")]);

	std::fs::write(Dir.join("src/input.txt"), "input").expect("restores input");

	std::fs::write(Dir.join("out/result.txt"), "drifted result")
		.expect("tampers output");

	let Codes:Vec<String> = Hosted::Certificate::Fresh(&Cert, &Dir)
		.into_iter()
		.map(|Each| Each.Code)
		.collect();

	assert_eq!(Codes, vec![String::from("DriftedOutput")]);

	std::fs::remove_file(Dir.join("out/result.txt")).expect("removes output");

	let Codes:Vec<String> = Hosted::Certificate::Fresh(&Cert, &Dir)
		.into_iter()
		.map(|Each| Each.Code)
		.collect();

	assert_eq!(Codes, vec![String::from("MissingOutput")]);

	let _ = std::fs::remove_dir_all(&Dir);
}

#[test]
fn Committed_Domain_Certificates_Share_One_Schema() {

	let Root = Repo_Root();

	let Cases = [
		(
			"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",

			"Maintain.FactKeys",

			"Maintain FactKeys",
		),

		(
			".config/land/generated/knowledge-dce/Certificate.json",

			"Maintain.KnowledgeDCE",

			"Maintain KnowledgeDCE",
		),

		(
			"Element/Mountain/Configuration/Generated/Tauri/Certificate.json",

			"tools.tauri-surface",

			"Maintain Tools TauriSurface",
		),
	];

	let mut Domains:Vec<String> = Vec::new();

	for (Relative, Domain, Generator) in Cases {
		let Cert = Hosted::Certificate::Read(&Root, Relative)
			.unwrap_or_else(|Why| panic!("{Relative}: {Why}"));

		assert_eq!(Cert.Schema, Hosted::Certificate::Schema);

		assert_eq!(Cert.Machine, Hosted::Derivation::MachineVersion);

		assert_eq!(Cert.Domain, Domain);

		assert_eq!(Cert.Generator, Generator);

		assert!(Cert.Key.Is_Canonical(), "{Relative}: key is canonical");

		assert!(
			Cert.Input.Is_Canonical(),

			"{Relative}: input key is canonical"
		);

		assert!(
			Hosted::Certificate::Verify(&Cert).is_empty(),

			"{Relative}: {:?}",

			Hosted::Certificate::Verify(&Cert)
		);

		Domains.push(Cert.Domain);
	}

	Domains.sort();

	Domains.dedup();

	assert_eq!(Domains.len(), 3, "three distinct domains share the schema");

	let FactKeys = Hosted::Certificate::Read(
		&Root,

		"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",
	)
	.expect("FactKeys certificate");

	assert!(
		Hosted::Certificate::Fresh(&FactKeys, &Root).is_empty(),

		"FactKeys certificate digests match disk: {:?}",

		Hosted::Certificate::Fresh(&FactKeys, &Root)
	);
}

struct Leaf;

impl Domain for Leaf {

	type Input = ();

	type Output = String;

	const ID:&'static str = "Test.Certificate.Leaf";

	const VERSION:&'static str = "1";

	fn Fingerprint(_Input:&()) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text("leaf");

		Ok(Fp)
	}

	fn Derive(_Input:&(), _Context:&Context<'_>) -> Result<String, Error> {
		Ok(String::from("leaf"))
	}

	fn Provenance(_Input:&(), Output:&String, Certificate:&mut Certificate) {
		Certificate.Generator = String::from("Test Leaf");

		Certificate.Regen = String::from("test leaf");

		Certificate.Policy = String::from("CheckedIn");

		Certificate.Outputs = vec![
			DigestRow::From_Text("leaf.txt", Output).With_Policy("CheckedIn"),
		];
	}
}

struct Upper;

impl Domain for Upper {

	type Input = ();

	type Output = String;

	const ID:&'static str = "Test.Certificate.Upper";

	const VERSION:&'static str = "1";

	fn Fingerprint(_Input:&()) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text("upper");

		Ok(Fp)
	}

	fn Derive(_Input:&(), Context:&Context<'_>) -> Result<String, Error> {
		let Leaf_Outcome = Context.Derive::<Leaf>(&())?;

		Ok(format!("{}:upper", Leaf_Outcome.Value))
	}

	fn Provenance(_Input:&(), Output:&String, Certificate:&mut Certificate) {
		Certificate.Generator = String::from("Test Upper");

		Certificate.Regen = String::from("test upper");

		Certificate.Policy = String::from("CheckedIn");

		Certificate.Outputs = vec![
			DigestRow::From_Text("upper.txt", Output).With_Policy("CheckedIn"),
		];
	}
}

#[test]
fn Engine_Stamps_Canonical_Provenance_Across_Domains() {

	let Machine = Machine::New();

	let Upper_Outcome = Machine.Derive::<Upper>(&()).expect("upper derives");

	let Leaf_Outcome = Machine.Derive::<Leaf>(&()).expect("leaf derives");

	for Outcome in [&Upper_Outcome.Certificate, &Leaf_Outcome.Certificate] {
		assert_eq!(Outcome.Schema, Hosted::Certificate::Schema);

		assert_eq!(Outcome.Machine, Hosted::Derivation::MachineVersion);

		assert_eq!(Outcome.Policy, "CheckedIn");

		assert!(!Outcome.Generator.is_empty());

		assert!(
			Hosted::Certificate::Verify(Outcome).is_empty(),

			"engine certificate verifies: {:?}",

			Hosted::Certificate::Verify(Outcome)
		);
	}

	assert_eq!(Upper_Outcome.Value, "leaf:upper");

	assert_eq!(Upper_Outcome.Certificate.Dependencies.len(), 1);

	assert_eq!(Upper_Outcome.Certificate.Dependencies[0].Domain, Leaf::ID);

	assert_eq!(
		Upper_Outcome.Certificate.Key,

		Machine::Fold_Key(
			&Upper_Outcome.Certificate.Input,

			&Upper_Outcome.Certificate.Dependencies
		)
	);

	assert_ne!(
		Upper_Outcome.Certificate.Key, Upper_Outcome.Certificate.Input,

		"predecessor key is folded into the caller key"
	);

	let Text = Hosted::Certificate::JSON(&Upper_Outcome.Certificate)
		.expect("engine certificate serialises");

	let Parsed =
		Hosted::Certificate::Parse(&Text).expect("engine certificate parses");

	assert_eq!(Parsed, Upper_Outcome.Certificate);

	let Root = Repo_Root();

	let FactKeys = Machine
		.Derive::<LibraryMaintain::Derivation::FactKeys::Domain>(
			&LibraryMaintain::Derivation::FactKeys::Input { Root:Root.clone() },
		)
		.expect("FactKeys derives");

	let Committed = Hosted::Certificate::Read(
		&Root,

		"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",
	)
	.expect("FactKeys certificate");

	assert_eq!(
		FactKeys.Certificate, Committed,

		"engine certificate equals the checked-in certificate"
	);
}
