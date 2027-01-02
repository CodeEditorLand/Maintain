//! # LanguageAssociations::Tests: pure table, render and domain contract tests
//!
//! ## Contract
//!
//! - `Fixture`: a small synthetic contribution fact plus supplemental manifest
//!   carrying extensions, filenames, filename patterns, aliases and a
//!   marketplace-only language.
//! - Tests cover canonical ordering, lowercasing, last-wins deduplication,
//!   alias lookup data, the incomplete-fact refusal, deterministic rendering,
//!   domain memory/persistent caching, certificate equality/verification and
//!   `Check`/`Emit` write-if-changed behavior under an OS temp directory only.
//!
//! ## Limits
//!
//! - Never writes under the repository root; no external tools or builds are
//!   invoked.

use std::sync::Arc;

use Hosted::Derivation::{Cache, Domain as _, FileStore, Machine};
use ::LanguageAssociations::{Compute, Facts, Model::Output_Schema};

use super::{
	Derive::{Domain, Input},
	Gate,
	Render,
};

fn Fixture() -> (String, String) {
	let Fact = serde_json::json!({
		"Schema":"Land.VSCodeContributions/1",
		"Scanned":2,
		"Skipped":0,
		"Extensions":[
			{
				"ID":"acme.two",
				"Directory":"acme.two",
				"Languages":[
					{
						"ID":"other",
						"Aliases":[],
						"Extensions":[".acme.md"],
						"Filenames":[],
						"FilenamePatterns":[],
					},
				],
			},
			{
				"ID":"acme.one",
				"Directory":"acme.one",
				"Languages":[
					{
						"ID":"acme",
						"Aliases":["Acme","acme"],
						"Extensions":[".acme",".acme.md"],
						"Filenames":["AcmeFile"],
						"FilenamePatterns":["*.acme.json","**/acme/*.md"],
					},
					{
						"ID":"yaml",
						"Aliases":["YAML","yaml"],
						"Extensions":[".yaml",".yml"],
						"Filenames":["Makefile"],
						"FilenamePatterns":["Makefile.*"],
					},
				],
			},
		],
	});

	let Supplemental = serde_json::json!({
		"Schema":"Land.LanguageAssociationsSupplemental/1",
		"Languages":[
			{
				"ID":"toml",
				"Aliases":["TOML","toml"],
				"Extensions":[".toml"],
				"Filenames":[],
				"FilenamePatterns":[],
			},
		],
		"Aliases":[
			{"Alias":"yml","Language":"yaml"},
			{"Alias":"ac","Language":"acme"},
		],
		"AlwaysIDs":["plaintext"],
	});

	(
		serde_json::to_string_pretty(&Fact).expect("fact json"),
		serde_json::to_string_pretty(&Supplemental).expect("supplemental json"),
	)
}

fn Output() -> ::LanguageAssociations::Model::Output {
	let (Fact, Supplemental) = Fixture();

	let Facts = Facts_Of(&Fact, &Supplemental).expect("fixture facts");

	Compute::Fn(&Facts).expect("fixture compute")
}

/// Decode the fixture's typed contribution rows and join them with the
/// supplemental text the way `Facts::Fn` joins the stored rows.
fn Facts_Of(
	Fact: &str,
	Supplemental: &str,
) -> Result<Facts::InputFacts, String> {
	Facts::From_Facts(
		{
			let Eliminated: Facts::ContributionFact = serde_json::from_value({
				let Eliminated: serde_json::Value = serde_json::from_str(Fact)
					.map_err(|Why| Why.to_string())?;
				Eliminated
			})
			.map_err(|Why| Why.to_string())?;
			Eliminated
		},
		Fact.as_bytes(),
		Supplemental,
	)
}

#[test]
fn Computes_Canonical_Tables() {
	let Computed = Output();

	assert_eq!(Computed.Schema, Output_Schema);

	assert_eq!(
		Computed.Counts,
		::LanguageAssociations::Model::Counts {
			Extensions: 6,
			Filenames: 2,
			FilenamePatterns: 3,
			Aliases: 7,
			Languages: 5,
			Supplemental: 1,
		}
	);

	let Extensions: Vec<(&str, &str)> = Computed
		.Extensions
		.iter()
		.map(|Row| (Row.Extension.as_str(), Row.Language.as_str()))
		.collect();

	assert_eq!(
		Extensions,
		vec![
			(".acme", "acme"),
			(".acme.md", "acme"),
			(".yaml", "yaml"),
			(".yml", "yaml"),
			(".acme.md", "other"),
			(".toml", "toml"),
		]
	);

	let Filenames: Vec<(&str, &str)> = Computed
		.Filenames
		.iter()
		.map(|Row| (Row.Filename.as_str(), Row.Language.as_str()))
		.collect();

	assert_eq!(Filenames, vec![("acmefile", "acme"), ("makefile", "yaml")]);

	let Patterns: Vec<(&str, &str, bool)> = Computed
		.FilenamePatterns
		.iter()
		.map(|Row| (Row.Pattern.as_str(), Row.Language.as_str(), Row.OnPath))
		.collect();

	assert_eq!(
		Patterns,
		vec![
			("*.acme.json", "acme", false),
			("**/acme/*.md", "acme", true),
			("makefile.*", "yaml", false),
		]
	);

	assert_eq!(
		Computed.LanguageIDs,
		vec!["acme", "other", "plaintext", "toml", "yaml"]
	);

	let Alias = |Key: &str| {
		Computed
			.Aliases
			.iter()
			.find(|Row| Row.Alias == Key)
			.map(|Row| Row.Language.as_str())
	};

	assert_eq!(Alias("acme"), Some("acme"));

	assert_eq!(Alias("ac"), Some("acme"));

	assert_eq!(Alias("yml"), Some("yaml"));

	assert_eq!(Alias("toml"), Some("toml"));

	assert_eq!(Alias("plaintext"), Some("plaintext"));

	assert!(
		Computed
			.Aliases
			.windows(2)
			.all(|Pair| Pair[0].Alias.as_str() < Pair[1].Alias.as_str()),
		"aliases sorted"
	);

	assert_eq!(Computed.Digest.len(), 64);

	assert_eq!(Computed.Digest, Compute::Digest_Of(&Computed));

	assert!(Computed.Findings.is_empty(), "{:?}", Computed.Findings);
}

#[test]
fn Refuses_Incomplete_Contribution_Fact() {
	let (Fact, Supplemental) = Fixture();

	let mut Value: serde_json::Value =
		serde_json::from_str(&Fact).expect("fact value");

	if let Some(Language) = Value
		.pointer_mut("/Extensions/1/Languages/0")
		.and_then(serde_json::Value::as_object_mut)
	{
		Language.remove("Filenames");
	}

	let Incomplete = serde_json::to_string(&Value).expect("incomplete json");

	let Facts = Facts_Of(&Incomplete, &Supplemental).expect("typed facts");

	let Why = Compute::Fn(&Facts).expect_err("incomplete fact must refuse");

	assert!(Why.contains("Filenames"), "{Why}");

	assert!(Why.contains("Rest Fact"), "{Why}");
}

#[test]
fn Refuses_Unknown_Supplemental_Alias_Target() {
	let (Fact, _) = Fixture();

	let Supplemental = serde_json::json!({
		"Schema":"Land.LanguageAssociationsSupplemental/1",
		"Languages":[],
		"Aliases":[{"Alias":"ghost","Language":"missing"}],
		"AlwaysIDs":[],
	});

	let Facts =
		Facts_Of(&Fact, &serde_json::to_string(&Supplemental).expect("json"))
			.expect("typed facts");

	let Why = Compute::Fn(&Facts).expect_err("unknown target must refuse");

	assert!(Why.contains("unknown language"), "{Why}");
}

#[test]
fn Renders_Deterministic_Rust_Projection() {
	let Computed = Output();

	let First = Render::Rust(&Computed);

	let Second = Render::Rust(&Computed);

	assert_eq!(First, Second);

	assert!(First.starts_with(
		"//! # Mountain::Generated::Fact::LanguageAssociations: generated language-association tables\n"
	));

	assert!(First.contains(
		"// Generated by Maintain LanguageAssociations (Land.LanguageAssociations/1); do not edit.\n"
	));

	assert!(First.ends_with('\n'));

	assert!(First.contains(
		"const STRINGS:&[&str] = &[\n\t\".acme\",\n\t\"acme\",\n\t\".acme.md\","
	));

	assert!(First.contains("const EXTENSION_COLUMNS:&[(u16, u16)] = &["));

	assert!(First.contains("\t(0, 1),\n\t(2, 1),\n\t(3, 4),\n"));

	assert!(
		First.contains(
			"const FILENAME_PATTERN_COLUMNS:&[(u16, u16, bool)] = &["
		)
	);

	assert!(
		First.contains(
			"\t(11, 1, false),\n\t(12, 1, true),\n\t(13, 4, false),\n"
		)
	);

	assert!(First.contains(
		"pub const EXTENSIONS:&[ExtensionRow] = &Build_Extensions();"
	));

	assert!(
		First.contains(
			"pub const FILENAMES:&[FilenameRow] = &Build_Filenames();"
		)
	);

	assert!(First.contains(
		"pub const FILENAME_PATTERNS:&[PatternRow] = &Build_Filename_Patterns();"
	));

	assert!(
		First.contains("pub const ALIASES:&[AliasRow] = &Build_Aliases();")
	);

	assert!(
		First.contains(
			"pub const LANGUAGE_IDS:&[&str] = &Build_Language_IDs();"
		)
	);

	assert!(First.contains("\t\"plaintext\",\n"));

	assert!(First.contains(&format!(
		"pub const DIGEST:&str = \"{}\";",
		Computed.Digest
	)));

	let Invariants = Render::Invariants(&Computed);

	assert!(
		Invariants.iter().all(|Each| Each.Ok),
		"invariants: {Invariants:?}"
	);
}

#[test]
fn Domain_Derives_From_Fixture_Caches_And_Verifies_Certificate() {
	let (Fact, Supplemental) = Fixture();

	let Root = std::env::temp_dir().join(format!(
		"land-language-associations-test-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Target")).expect("store dir");

	std::fs::create_dir_all(Root.join("Element/Mountain/Configuration"))
		.expect("supplemental dir");

	let Value: serde_json::Value =
		serde_json::from_str(&Fact).expect("fact value");

	Rest::Fact::Upstream::Contribution::Write::Fn(
		&Root.join(Facts::Contribution_Path),
		&Value,
	)
	.expect("publish contribution rows");

	std::fs::write(Root.join(Facts::Supplemental_Path), &Supplemental)
		.expect("write supplemental");

	let Input = Input::New(&Root);

	let Machine = Machine::New();

	let First = Machine.Derive::<Domain>(&Input).expect("first derive");

	assert_eq!(First.Cache, Cache::Computed);

	let Second = Machine.Derive::<Domain>(&Input).expect("second derive");

	assert_eq!(Second.Cache, Cache::Memory);

	assert_eq!(First.Value, Second.Value);

	assert_eq!(First.Certificate, Second.Certificate);

	let Encoded = <Domain as Hosted::Derivation::Domain>::Encode(&First.Value)
		.expect("encode");

	assert_eq!(
		<Domain as Hosted::Derivation::Domain>::Decode(&Encoded)
			.expect("decode"),
		First.Value
	);

	let Rust_Text = Render::Rust(&First.Value);

	let Air_Text = Render::Air_MIME_Text(&Input);

	let Certificate_Text = Render::Certificate_Text(
		&Input,
		&First.Value,
		&[
			(Render::Language_Associations_Rust_Path, Rust_Text.as_str()),
			(Render::Air_MIME_Path, Air_Text.as_str()),
		],
	);

	assert_eq!(
		Hosted::Certificate::Parse(&Certificate_Text)
			.expect("parse certificate"),
		First.Certificate
	);

	assert!(
		Hosted::Certificate::Verify(&First.Certificate).is_empty(),
		"{:?}",
		Hosted::Certificate::Verify(&First.Certificate)
	);

	let Store_Root = Root.join("cache");

	assert_eq!(
		Machine::With_Store({
			let Eliminated: Arc<dyn Hosted::Derivation::Store> =
				Arc::new(FileStore::New(&Store_Root));
			Eliminated
		})
		.Derive::<Domain>(&Input)
		.expect("stored derive")
		.Cache,
		Cache::Computed
	);

	let Replayed = Machine::With_Store({
		let Eliminated: Arc<dyn Hosted::Derivation::Store> =
			Arc::new(FileStore::New(&Store_Root));
		Eliminated
	})
	.Derive::<Domain>(&Input)
	.expect("replayed derive");

	assert_eq!(Replayed.Cache, Cache::Persistent);

	assert_eq!(Replayed.Value, First.Value);

	let Emission = Machine.Emit::<Domain>(&Input).expect("emit");

	assert_eq!(Emission.Emitted.len(), 3);

	assert!(Emission.Emitted.iter().all(|Each| Each.Changed));

	assert!(
		Machine
			.Emit::<Domain>(&Input)
			.expect("no-op emit")
			.Emitted
			.iter()
			.all(|Each| !Each.Changed)
	);

	assert_eq!(
		std::fs::read_to_string(
			Root.join(Render::Language_Associations_Certificate_Path)
		)
		.expect("committed certificate"),
		Certificate_Text
	);

	assert!(
		Machine
			.Check::<Domain>(&Input)
			.expect("check")
			.iter()
			.all(|Each| !Each.Changed)
	);

	assert!(
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(
			&First.Certificate,
			&Root
		)
		.is_empty(),
		"{:?}",
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(
			&First.Certificate,
			&Root
		)
	);

	Gate::Check(&Root).expect("gate check after emit");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Validate_Hooks_Refuse_Empty_And_Inconsistent_Rows() {
	let Computed = Output();

	assert!(::LanguageAssociations::Model::Validate_Output(&Computed).is_ok());

	let mut Wrong_Counts = Computed.clone();

	Wrong_Counts.Counts.Extensions += 1;

	assert!(
		::LanguageAssociations::Model::Validate_Output(&Wrong_Counts).is_err()
	);

	let mut Unsorted = Computed.clone();

	Unsorted.LanguageIDs = vec![String::from("yaml"), String::from("acme")];

	Unsorted.Counts.Languages = 2;

	assert!(::LanguageAssociations::Model::Validate_Output(&Unsorted).is_err());

	let mut Bad = Computed.clone();

	Bad.Extensions[0].Extension = String::new();

	assert!(
		::LanguageAssociations::Model::Validate_Extension_Row(
			&Bad.Extensions[0]
		)
		.is_err()
	);

	let mut Bad = Computed.clone();

	Bad.Findings.push(::LanguageAssociations::Model::Finding {
		Severity: String::from("Error"),

		Code: String::new(),

		Message: String::from("message"),

		Subject: None,
	});

	assert!(
		::LanguageAssociations::Model::Validate_Finding(
			Bad.Findings.last().unwrap()
		)
		.is_err()
	);
}
