//! # LibraryMaintain::Test::Derivation: shared-domain catalog, parity and caching
//!
//! ## Contract
//!
//! - `Catalog_Registers_All_Domains_And_Is_Valid`: every wired adapter appears
//!   once with a non-empty version/description and a canonical id, and
//!   `Catalog::Validate` reports no structural findings.
//! - `FactKeys_Domain_Matches_Compute_And_Reuses`: the typed domain output is
//!   byte-identical to `Derive::FactKeys::Compute::Fn`, the leaf key equals its
//!   input key, and the second call is a memory hit.
//! - `FactKeys_Persistent_Cache_Roundtrips_Typed_Output`: a second machine over
//!   the same scratch `FileStore` returns the typed output from disk.
//! - `KnowledgeDCE_Domain_Matches_Run_In_Memory`: the typed adapter output
//!   matches `KnowledgeDCE::Run::Fn(Write:false)`, the engine certificate
//!   equals the parsed canonical certificate, one input value ingests the
//!   sources exactly once across `Fingerprint` + `Derive`, the typed output
//!   round-trips through `Encode`/`Decode`, and the second call is a memory
//!   hit.
//! - `ServiceGraph_Domain_Returns_Typed_Result_And_Reuses`: the typed
//!   `Result::Struct` summary/findings match the direct `ServiceGraph::Derive`
//!   call, the certificate stamps canonical provenance (generator, regen,
//!   policy, findings and summary metadata), the typed result round-trips
//!   through `Encode`/`Decode` and the second call is a memory hit.
//! - `ServiceGraph_Persistent_Cache_Roundtrips_Typed_Output`: a second machine
//!   over the same scratch `FileStore` returns the same typed result and
//!   certificate from disk.
//! - `Catalog_Rows_Expose_Emit_Check_And_Find` and
//!   `Catalog_Emit_And_Check_Validator_Domain_Has_No_Artifacts`: every row
//!   resolves by id, unknown ids return `None`, and a validator-row domain
//!   emits/checks an empty artifact list.
//! - `Provenance_And_Tools_Domains_Stamp_Canonical_Certificates`: the
//!   `tools.build-config`, `tools.nls` and `Maintain.Provenance` domains stamp
//!   generator, regeneration command, policy, invariant and metadata fields.
//!   `tools.nls` is `CheckedIn` because it emits the four typed NLS projections
//!   owned by its generation-ledger row; the other two stay `DirectiveOnly`.
//! - `FeatureMatrix_Provenance_Equals_Rendered_Canonical_Certificate`: the
//!   rendered `Certificate.json` parses to exactly `Outcome.Certificate` and
//!   passes `Hosted::Certificate::Verify`.
//! - `Conformance_Domain_Attests_Manifest_And_Reuses`: the
//!   `Maintain.Conformance` domain validates the typed Reactor conformance
//!   rows, stamps a canonical `Land.Certificate/1` envelope whose metadata
//!   records that behavioural suites were not executed, verifies fresh against
//!   disk and memoizes on the second call.
//! - `Conformance_Committed_Certificate_Equals_Derived_Outcome`: the checked-in
//!   `Certificates.certificate.json` equals the derived engine certificate, the
//!   rendered certificate text and the catalog artifact check.
//! - `Conformance_Encode_Roundtrips_And_Rejects_Garbage`: the typed output
//!   round-trips through `Encode`/`Decode`.
//! - `Conformance_Rejects_Inconsistent_Manifest_In_Scratch`: a scratch tree (OS
//!   temp dir only) publishes typed rows into a scratch store and proves
//!   structural-exact, counts and exact-surface violations are reported as
//!   certificate findings, a valid row set emits its canonical certificate
//!   write-if-changed, and a row change makes the artifact stale.
//!
//! ## Limits
//!
//! - No test writes repository artifacts; the persistent-cache case writes only
//!   under the OS temp directory and removes it. The KnowledgeDCE and
//!   ServiceGraph parity cases read the committed repository tree and are
//!   intentionally the slow cases.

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
	path::{Path, PathBuf},
	sync::Arc,
};

use Hosted::Derivation::{Cache, FileStore, Machine, Store};
use LibraryMaintain::Derivation::{
	Catalog,
	FactKeys,
	KnowledgeDCE,
	ServiceGraph as ServiceGraphDerivation,
};

mod Registration;

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

#[test]
fn Catalog_Registers_All_Domains_And_Is_Valid() {
	let IDs:Vec<&str> = Catalog::All().iter().map(|Each| Each.ID).collect();

	assert_eq!(
		IDs,
		vec![
			"Maintain.FactKeys",
			"Maintain.KnowledgeDCE",
			"Maintain.ServiceGraph",
			"Maintain::FeatureMatrix",
			"Maintain.FeatureCore",
			"Maintain.FeatureConformance",
			"Store.Freeze.Platform",
			"tools.tauri-surface",
			"tools.build-config",
			"tools.nls",
			"Maintain.Provenance",
			"Maintain.RestFacts",
			"Maintain.ContributionGraph",
			"Maintain.Conformance",
			"Maintain.LanguageAssociations",
			"Maintain.AssetTables",
			"Maintain.Codegen.DTO",
			"Maintain.ReactorDescriptors",
			"Maintain.CommandWire",
			"Maintain.TestBuildContract",
			"Maintain.DecisionPolicy",
			"Maintain.StateAuthority",
			"Maintain.Ownership",
			"Maintain.WorkspaceTopology",
		]
	);

	let Findings = Catalog::Validate();

	assert!(Findings.is_empty(), "catalog findings: {Findings:?}");
}

#[test]
fn FactKeys_Domain_Matches_Compute_And_Reuses() {
	let Root = root();

	let Machine = Machine::New();

	let Input = FactKeys::Input { Root:Root.clone() };

	let Direct = LibraryMaintain::Derive::FactKeys::Compute::Fn(&Root)
		.expect("direct compute");

	let First =
		Machine.Derive::<FactKeys::Domain>(&Input).expect("domain derive");

	assert_eq!(First.Cache, Cache::Computed);

	assert_eq!(First.Value.Keys, Direct.Keys);

	assert_eq!(First.Value.Certificate, Direct.Certificate);

	assert_eq!(First.Value.SCM, Direct.SCM);

	assert_eq!(First.Value.Language, Direct.Language);

	assert_eq!(First.Key, First.Input);

	assert!(First.Key.Is_Canonical());

	let Second =
		Machine.Derive::<FactKeys::Domain>(&Input).expect("cached derive");

	assert_eq!(Second.Cache, Cache::Memory);

	assert_eq!(Second.Key, First.Key);

	assert_eq!(Second.Value.Keys, First.Value.Keys);

	assert_eq!(Machine.Stats().MemoryHits, 1);
}

#[test]
fn FactKeys_Persistent_Cache_Roundtrips_Typed_Output() {
	let Root = root();

	let CacheDir = std::env::temp_dir()
		.join(format!("maintain-derivation-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&CacheDir);

	let Store:Arc<dyn Store> = Arc::new(FileStore::New(CacheDir.clone()));

	let Input = FactKeys::Input { Root };

	let First = Machine::With_Store(Store.clone())
		.Derive::<FactKeys::Domain>(&Input)
		.expect("first derive");

	let Second = Machine::With_Store(Store)
		.Derive::<FactKeys::Domain>(&Input)
		.expect("persistent derive");

	assert_eq!(First.Cache, Cache::Computed);

	assert_eq!(Second.Cache, Cache::Persistent);

	assert_eq!(Second.Key, First.Key);

	assert_eq!(Second.Value.Keys, First.Value.Keys);

	assert_eq!(Second.Value.Certificate, First.Value.Certificate);

	assert_eq!(Second.Value.SCM, First.Value.SCM);

	assert_eq!(Second.Value.Language, First.Value.Language);

	let _ = std::fs::remove_dir_all(&CacheDir);
}

#[test]
fn KnowledgeDCE_Domain_Matches_Run_In_Memory() {
	let Root = root();

	let Direct = LibraryMaintain::KnowledgeDCE::Run::Fn(
		&Root,
		&LibraryMaintain::KnowledgeDCE::Run::Options {
			Write:false,
			Services:true,
		},
	)
	.expect("direct run");

	let Machine = Machine::New();

	let Input = KnowledgeDCE::Input::New(Root.clone());

	assert_eq!(Input.Ingest_Count(), 0);

	let First =
		Machine.Derive::<KnowledgeDCE::Domain>(&Input).expect("domain derive");

	assert_eq!(First.Cache, Cache::Computed);

	assert_eq!(Input.Ingest_Count(), 1);

	assert_eq!(First.Value.Ok, Direct.Ok);

	assert_eq!(First.Value.Plan, Direct.Plan);

	assert_eq!(First.Value.Certificate, Direct.Certificate);

	assert_eq!(First.Value.State, Direct.State);

	assert_eq!(First.Value.Texts.Plan, Direct.Texts.Plan);

	assert_eq!(First.Value.Texts.Certificate, Direct.Texts.Certificate);

	assert_eq!(First.Value.Texts.State, Direct.Texts.State);

	assert_eq!(First.Value.Texts.RouteDispatch, Direct.Texts.RouteDispatch);

	assert_eq!(First.Value.Invariants.len(), Direct.Invariants.len());

	assert_eq!(First.Value.Stages.len(), Direct.Stages.len());

	assert!(First.Key.Is_Canonical());

	let Parsed = Hosted::Certificate::Parse(&First.Value.Texts.Certificate)
		.expect("canonical certificate");

	assert_eq!(Parsed, First.Certificate);

	assert_eq!(Parsed.Key, First.Key);

	let Encoded = <KnowledgeDCE::Domain as Hosted::Derivation::Domain>::Encode(
		&First.Value,
	)
	.expect("encode typed output");

	let Decoded =
		<KnowledgeDCE::Domain as Hosted::Derivation::Domain>::Decode(&Encoded)
			.expect("decode typed output");

	assert_eq!(Decoded, First.Value);

	assert!(
		<KnowledgeDCE::Domain as Hosted::Derivation::Domain>::Decode(
			b"not json"
		)
		.is_none()
	);

	let Second =
		Machine.Derive::<KnowledgeDCE::Domain>(&Input).expect("cached derive");

	assert_eq!(Second.Cache, Cache::Memory);

	assert_eq!(Second.Key, First.Key);

	assert_eq!(Second.Value.Plan, First.Value.Plan);

	assert_eq!(Input.Ingest_Count(), 1);

	// A fresh input performs its own single ingest and then reuses the
	// machine's memo; the first input's snapshot is untouched.
	let Fresh = KnowledgeDCE::Input::New(Root.clone());

	assert_eq!(Fresh.Ingest_Count(), 0);

	let Third = Machine
		.Derive::<KnowledgeDCE::Domain>(&Fresh)
		.expect("fresh input derive");

	assert_eq!(Third.Cache, Cache::Memory);

	assert_eq!(Third.Key, First.Key);

	assert_eq!(Fresh.Ingest_Count(), 1);

	assert_eq!(Input.Ingest_Count(), 1);
}

#[test]
fn ServiceGraph_Domain_Returns_Typed_Result_And_Reuses() {
	let Root = root();

	let Input = ServiceGraphDerivation::Input {
		Root:Root.clone(),

		Options:LibraryMaintain::ServiceGraph::Options::Struct::default(),
	};

	let Direct = LibraryMaintain::ServiceGraph::Derive::Fn(&Input)
		.expect("direct derive");

	let Machine = Machine::New();

	let First = Machine
		.Derive::<ServiceGraphDerivation::Domain>(&Input)
		.expect("domain derive");

	assert_eq!(
		serde_json::to_value(&First.Value.Summary).expect("summary json"),
		serde_json::to_value(&Direct.Summary).expect("direct summary json")
	);

	assert_eq!(First.Value.Findings.len(), Direct.Findings.len());

	assert_eq!(First.Key, First.Input);

	assert!(First.Key.Is_Canonical());

	assert_eq!(First.Certificate.Schema, "Land.Certificate/1");

	assert_eq!(First.Certificate.Generator, "Maintain ServiceGraph");

	assert_eq!(First.Certificate.Policy, "DirectiveOnly");

	assert!(!First.Certificate.Regen.is_empty());

	assert_eq!(First.Certificate.Findings, First.Findings);

	assert_eq!(First.Certificate.Findings.len(), First.Value.Findings.len());

	assert!(First.Certificate.Metadata.contains_key("Summary"));

	assert_eq!(First.Certificate.Invariants.len(), 1);

	assert_eq!(First.Certificate.Invariants[0].ID, "Findings");

	let Encoded =
		<ServiceGraphDerivation::Domain as Hosted::Derivation::Domain>::Encode(
			&Direct,
		)
		.expect("encode typed result");

	let Decoded =
		<ServiceGraphDerivation::Domain as Hosted::Derivation::Domain>::Decode(
			&Encoded,
		)
		.expect("decode typed result");

	assert_eq!(
		serde_json::to_value(&Decoded).expect("decoded json"),
		serde_json::to_value(&Direct).expect("direct json")
	);

	assert!(
		<ServiceGraphDerivation::Domain as Hosted::Derivation::Domain>::Decode(
			b"{"
		)
		.is_none()
	);

	let Second = Machine
		.Derive::<ServiceGraphDerivation::Domain>(&Input)
		.expect("cached derive");

	assert_eq!(Second.Cache, Cache::Memory);

	assert_eq!(Second.Key, First.Key);
}

#[test]
fn ServiceGraph_Persistent_Cache_Roundtrips_Typed_Output() {
	let Root = root();

	let Input = ServiceGraphDerivation::Input {
		Root:Root.clone(),

		Options:LibraryMaintain::ServiceGraph::Options::Struct::default(),
	};

	let CacheDir = std::env::temp_dir().join(format!(
		"maintain-servicegraph-derivation-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&CacheDir);

	let Store:Arc<dyn Store> = Arc::new(FileStore::New(CacheDir.clone()));

	let First = Machine::With_Store(Store.clone())
		.Derive::<ServiceGraphDerivation::Domain>(&Input)
		.expect("first derive");

	assert_eq!(First.Cache, Cache::Computed);

	let Second = Machine::With_Store(Store)
		.Derive::<ServiceGraphDerivation::Domain>(&Input)
		.expect("persistent derive");

	assert_eq!(Second.Cache, Cache::Persistent);

	assert_eq!(Second.Key, First.Key);

	assert_eq!(Second.Input, First.Input);

	assert_eq!(Second.Certificate, First.Certificate);

	assert_eq!(
		serde_json::to_value(&Second.Value).expect("cached json"),
		serde_json::to_value(&First.Value).expect("first json")
	);

	let _ = std::fs::remove_dir_all(&CacheDir);
}

#[test]
fn Catalog_Rows_Expose_Emit_Check_And_Find() {
	let IDs = Catalog::IDs();

	assert_eq!(IDs.len(), 24);

	assert_eq!(IDs.len(), LibraryMaintain::Registry::Derivations().len());

	for ID in &IDs {
		let Entry = Catalog::Find(ID).unwrap_or_else(|| panic!("missing {ID}"));

		assert_eq!(Entry.ID, *ID);

		assert!(!Entry.Version.is_empty());

		assert!(!Entry.Description.is_empty());
	}

	assert!(Catalog::Find("Maintain.DoesNotExist").is_none());

	let Machine = Machine::New();

	assert!(
		Catalog::Emit_One("Maintain.DoesNotExist", &Machine, &root()).is_none()
	);

	assert!(
		Catalog::Check_One("Maintain.DoesNotExist", &Machine, &root())
			.is_none()
	);
}

#[test]
fn Catalog_Emit_And_Check_Validator_Domain_Has_No_Artifacts() {
	let Root = root();

	let Machine = Machine::New();

	let Emitted = Catalog::Emit_One("tools.build-config", &Machine, &Root)
		.expect("registered row")
		.expect("emit");

	assert!(Emitted.is_empty());

	let Stale = Catalog::Check_One("tools.build-config", &Machine, &Root)
		.expect("registered row")
		.expect("check");

	assert!(Stale.is_empty());

	// The platform-freeze certificate is build-only: the catalog does not
	// expect it committed, so its repository check is a no-op.
	let Build_Only =
		Catalog::Check_One("Store.Freeze.Platform", &Machine, &Root)
			.expect("registered row")
			.expect("check");

	assert!(Build_Only.is_empty());
}

#[test]
fn Provenance_And_Tools_Domains_Stamp_Canonical_Certificates() {
	let Root = root();

	let Build = Machine::New()
		.Derive::<LibraryMaintain::Tools::Derive::BuildConfigDomain>(
			&LibraryMaintain::Tools::Derive::BuildConfigInput {
				Root:Root.clone(),
			},
		)
		.expect("build-config derive");

	assert_eq!(Build.Certificate.Schema, "Land.Certificate/1");

	assert_eq!(Build.Certificate.Generator, "Maintain Tools BuildConfig");

	assert_eq!(Build.Certificate.Policy, "DirectiveOnly");

	assert!(!Build.Certificate.Regen.is_empty());

	assert_eq!(Build.Certificate.Findings, Build.Findings);

	assert_eq!(Build.Certificate.Invariants.len(), 1);

	assert_eq!(Build.Certificate.Invariants[0].ID, "Checks");

	assert!(Build.Certificate.Metadata.contains_key("Checks"));

	assert!(Build.Certificate.Metadata.contains_key("Rows"));

	let Scratch = std::env::temp_dir()
		.join(format!("maintain-nls-derivation-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Scratch);

	std::fs::create_dir_all(Scratch.join("out")).expect("scratch dir");

	let NLS = Machine::New()
		.Derive::<LibraryMaintain::Tools::Derive::NLSDomain>(
			&LibraryMaintain::Tools::Derive::NLSInput {
				Root:Scratch.clone(),
				Locale:None,
				Directories:vec![Scratch.join("out")],
			},
		)
		.expect("nls derive");

	assert_eq!(NLS.Certificate.Schema, "Land.Certificate/1");

	assert_eq!(NLS.Certificate.Generator, "Maintain Tools NLS");

	assert_eq!(NLS.Certificate.Policy, "CheckedIn");

	assert!(!NLS.Certificate.Regen.is_empty());

	assert_eq!(NLS.Certificate.Findings, NLS.Findings);

	assert_eq!(NLS.Certificate.Invariants.len(), 1);

	assert_eq!(NLS.Certificate.Invariants[0].ID, "Checks");

	assert!(NLS.Certificate.Metadata.contains_key("Rows"));

	let _ = std::fs::remove_dir_all(&Scratch);

	let Manifest = Machine::New()
		.Derive::<LibraryMaintain::Provenance::Domain::Domain>(
			&LibraryMaintain::Provenance::Domain::Input { Root:Root.clone() },
		)
		.expect("provenance derive");

	assert_eq!(Manifest.Certificate.Schema, "Land.Certificate/1");

	assert_eq!(Manifest.Certificate.Generator, "Maintain Provenance");

	assert_eq!(Manifest.Certificate.Policy, "DirectiveOnly");

	assert!(!Manifest.Certificate.Regen.is_empty());

	assert_eq!(Manifest.Certificate.Outputs.len(), 0);

	assert_eq!(Manifest.Certificate.Invariants.len(), 1);

	assert!(Manifest.Certificate.Invariants[0].Ok);
}

#[test]
fn FeatureMatrix_Provenance_Equals_Rendered_Canonical_Certificate() {
	let Root = root();

	let Outcome = Machine::New()
		.Derive::<LibraryMaintain::FeatureMatrix::Derive::Domain>(
			&LibraryMaintain::FeatureMatrix::Derive::Input::New(&Root),
		)
		.expect("feature-matrix derive");

	let Text = LibraryMaintain::FeatureMatrix::Matrix::Certificate_JSON(
		&Root,
		&Outcome.Value,
	)
	.expect("rendered certificate");

	let Parsed =
		Hosted::Certificate::Parse(&Text).expect("canonical certificate");

	assert_eq!(Parsed, Outcome.Certificate);

	assert_eq!(Parsed.Schema, "Land.Certificate/1");

	assert_eq!(Parsed.Generator, "Maintain FeatureMatrix");

	assert_eq!(Parsed.Policy, "CheckedIn");

	assert_eq!(Parsed.Key, Outcome.Key);

	let mut Unique:Vec<&str> =
		Outcome.Value.Gaps.iter().map(|Each| Each.ID.as_str()).collect();

	Unique.sort();

	Unique.dedup();

	assert_eq!(Parsed.Findings.len(), Unique.len());

	let Problems = Hosted::Certificate::Verify(&Parsed);

	assert!(Problems.is_empty(), "certificate problems: {Problems:?}");
}

#[test]
fn Conformance_Domain_Attests_Manifest_And_Reuses() {
	let Root = root();

	let Input =
		LibraryMaintain::Derivation::Conformance::Input { Root:Root.clone() };

	let Machine = Machine::New();

	let First = Machine
		.Derive::<LibraryMaintain::Derivation::Conformance::Domain>(&Input)
		.expect("conformance derive");

	assert_eq!(First.Cache, Cache::Computed);

	assert!(First.Value.Ok(), "problems: {:?}", First.Value.Problems);

	assert!(First.Value.Certificates > 0);

	assert!(
		First.Value.Exact_Certificates <= First.Value.Behavioural_Certificates
	);

	assert_eq!(
		First.Value.Behavioural_Certificates
			+ First.Value.Structural_Certificates,
		First.Value.Certificates
	);

	assert!(First.Value.Exact_Surfaces <= First.Value.Exact_Certificates);

	assert_eq!(First.Value.Schema_Version, 1);

	assert_eq!(
		First.Value.Manifest_Generator,
		"Mountain::IPC::ReactorConformance::Report::Export"
	);

	assert_eq!(First.Value.Manifest_Digest.len(), 64);

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Stored_Rows = ::Store::Derived::Read::Fn(
		&Store_Path,
		::Store::Derived::Kind::Enum::ReactorConformanceCertificate,
	)
	.unwrap_or_else(|Why| {
		panic!(
			"typed conformance rows in {}: {Why}; run the gated export \
			 `{}`",
			Store_Path.display(),
			LibraryMaintain::Derivation::Conformance::Manifest_Refresh_Command
		)
	});

	let Encoded:Vec<(String, Vec<u8>)> = Stored_Rows
		.iter()
		.map(|Row| {
			(
				Row.Key.clone(),
				::Store::Derived::Codec::Encode(Row)
					.expect("encode conformance row"),
			)
		})
		.collect();

	assert_eq!(
		First.Value.Manifest_Digest,
		::Store::Derived::Digest::Rows(&Encoded)
	);

	assert!(First.Value.Manifest_Bytes > 0);

	assert_eq!(First.Certificate.Schema, "Land.Certificate/1");

	assert_eq!(First.Certificate.Machine, Hosted::Derivation::MachineVersion);

	assert_eq!(First.Certificate.Domain, "Maintain.Conformance");

	assert_eq!(First.Certificate.Generator, "Maintain Conformance");

	assert_eq!(First.Certificate.Version, "conformance/2");

	assert_eq!(First.Certificate.Policy, "CheckedIn");

	assert_eq!(
		First.Certificate.Regen,
		LibraryMaintain::Derivation::Conformance::Regen_Command
	);

	assert_eq!(First.Certificate.Input, First.Key);

	assert_eq!(First.Certificate.Key, First.Key);

	assert!(First.Certificate.Dependencies.is_empty());

	assert_eq!(
		First.Certificate.Inputs.len(),
		LibraryMaintain::Derivation::Conformance::Inputs.len()
	);

	assert_eq!(
		First.Certificate.Inputs[0].Path,
		LibraryMaintain::Derivation::Conformance::Inputs[0]
	);

	assert_eq!(First.Certificate.Inputs[0].Kind, "Glob");

	assert_eq!(First.Certificate.Inputs[0].SHA256.len(), 64);

	assert!(First.Certificate.Outputs.is_empty());

	assert!(First.Certificate.Findings.is_empty());

	assert!(First.Certificate.Invariants.iter().all(|Each| Each.Ok));

	assert_eq!(First.Certificate.Invariants.len(), 3);

	assert_eq!(
		First
			.Certificate
			.Metadata
			.get("Evidence")
			.and_then(serde_json::Value::as_str),
		Some("RecordedManifestOnly")
	);

	assert_eq!(
		First
			.Certificate
			.Metadata
			.get("BehaviouralSuitesExecuted")
			.and_then(serde_json::Value::as_bool),
		Some(false)
	);

	assert_eq!(
		First
			.Certificate
			.Metadata
			.get("EvidenceTable")
			.and_then(serde_json::Value::as_str),
		Some(LibraryMaintain::Derivation::Conformance::Evidence_Table)
	);

	let Problems = Hosted::Certificate::Verify(&First.Certificate);

	assert!(Problems.is_empty(), "certificate problems: {Problems:?}");

	let Fresh = Hosted::Certificate::Fresh(&First.Certificate, &Root);

	assert!(Fresh.is_empty(), "certificate freshness: {Fresh:?}");

	let Second = Machine
		.Derive::<LibraryMaintain::Derivation::Conformance::Domain>(&Input)
		.expect("cached derive");

	assert_eq!(Second.Cache, Cache::Memory);

	assert_eq!(Second.Key, First.Key);

	assert_eq!(Second.Value, First.Value);

	assert_eq!(Second.Certificate, First.Certificate);
}

#[test]
fn Conformance_Committed_Certificate_Equals_Derived_Outcome() {
	let Root = root();

	let Machine = Machine::New();

	let Input =
		LibraryMaintain::Derivation::Conformance::Input { Root:Root.clone() };

	let Outcome = Machine
		.Derive::<LibraryMaintain::Derivation::Conformance::Domain>(&Input)
		.expect("conformance derive");

	let Relative =
		LibraryMaintain::Derivation::Conformance::Certificate_Relative;

	let Committed =
		Hosted::Certificate::Read(&Root, Relative).unwrap_or_else(|Why| {
			panic!(
				"{Relative}: {Why}; regenerate with `{}`",
				LibraryMaintain::Derivation::Conformance::Regen_Command
			)
		});

	assert_eq!(
		Committed,
		Outcome.Certificate,
		"committed conformance certificate is stale; regenerate with `{}`",
		LibraryMaintain::Derivation::Conformance::Regen_Command
	);

	assert_eq!(Committed.Input, Outcome.Key);

	assert_eq!(Committed.Key, Outcome.Key);

	let Text = LibraryMaintain::Derivation::Conformance::Certificate_Text(
		&Root,
		&Outcome.Value,
	)
	.expect("rendered certificate");

	assert_eq!(
		Text.as_bytes(),
		std::fs::read(Root.join(Relative))
			.expect("committed certificate bytes")
			.as_slice()
	);

	let Checked = Catalog::Check_One("Maintain.Conformance", &Machine, &Root)
		.expect("registered row")
		.expect("check");

	assert!(
		Checked.is_empty(),
		"conformance certificate is stale: {Checked:?}"
	);
}

#[test]
fn Conformance_Encode_Roundtrips_And_Rejects_Garbage() {
	let Root = root();

	let Machine = Machine::New();

	let Outcome = Machine
		.Derive::<LibraryMaintain::Derivation::Conformance::Domain>(
			&LibraryMaintain::Derivation::Conformance::Input { Root },
		)
		.expect("conformance derive");

	let Encoded =
		<LibraryMaintain::Derivation::Conformance::Domain as Hosted::Derivation::Domain>::Encode(
			&Outcome.Value,
		)
		.expect("encode typed output");

	let Decoded =
		<LibraryMaintain::Derivation::Conformance::Domain as Hosted::Derivation::Domain>::Decode(
			&Encoded,
		)
		.expect("decode typed output");

	assert_eq!(Decoded, Outcome.Value);

	assert!(
		<LibraryMaintain::Derivation::Conformance::Domain as Hosted::Derivation::Domain>::Decode(
			b"not json"
		)
		.is_none()
	);
}

fn Conformance_Manifest() -> serde_json::Value {
	serde_json::json!({
		"certificates": [
			{
				"checks": 1,
				"exact": false,
				"failed": 0,
				"family": "Routing",
				"fidelity": "Unverified",
				"gaps": 0,
				"oracle": "Structural",
				"passed": 1,
				"suite": "Routing::Policy",
				"surface": "Routing::Beta",
				"unsupported": 0
			},
			{
				"checks": 2,
				"exact": true,
				"failed": 0,
				"family": "State",
				"fidelity": "Exact",
				"gaps": 0,
				"oracle": "Behavioural",
				"passed": 2,
				"suite": "State::Alpha",
				"surface": "State::Alpha",
				"unsupported": 0
			}
		],
		"counts": {
			"certificates": 2,
			"exactCertificates": 1,
			"exactSurfaces": 1,
			"families": 2
		},
		"exactSurfaces": ["State::Alpha"],
		"families": ["Routing", "State"],
		"generator": "Mountain::IPC::ReactorConformance::Report::Export",
		"report": {
			"checks": 3,
			"exact": true,
			"failed": 0,
			"fidelity": "Exact",
			"gaps": 0,
			"passed": 3,
			"suites": 2,
			"unsupported": 0
		},
		"schemaVersion": 1
	})
}

fn Row_Column(
	Name:&str,

	Value:::Store::Derived::Value::Enum,
) -> ::Store::Derived::Column::Type {
	::Store::Derived::Column::Type { Name:Name.to_string(), Value }
}

fn Row_Text(Name:&str, Value:&str) -> ::Store::Derived::Column::Type {
	Row_Column(Name, ::Store::Derived::Value::Enum::Text(Value.to_string()))
}

fn Row_Unsigned(Name:&str, Value:u64) -> ::Store::Derived::Column::Type {
	Row_Column(Name, ::Store::Derived::Value::Enum::Unsigned(Value))
}

fn Row_Flag(Name:&str, Value:bool) -> ::Store::Derived::Column::Type {
	Row_Column(Name, ::Store::Derived::Value::Enum::Flag(Value))
}

fn Row_List(Name:&str, Values:Vec<String>) -> ::Store::Derived::Column::Type {
	Row_Column(Name, ::Store::Derived::Value::Enum::TextList(Values))
}

fn Manifest_Strings(Value:&serde_json::Value) -> Vec<String> {
	Value
		.as_array()
		.expect("string array")
		.iter()
		.map(|Each| Each.as_str().expect("string entry").to_string())
		.collect()
}

fn Conformance_Rows(
	Manifest:&serde_json::Value,
) -> Vec<::Store::Derived::Row::Type> {
	let mut Rows:Vec<::Store::Derived::Row::Type> = Vec::new();

	for Entry in
		Manifest["certificates"].as_array().expect("certificates array")
	{
		let Surface = Entry["surface"].as_str().expect("surface").to_string();

		let Family = Entry["family"].as_str().expect("family").to_string();

		Rows.push(::Store::Derived::Row::Type {
			Kind:::Store::Derived::Kind::Enum::ReactorConformanceCertificate,

			Key:format!("Certificate/{Surface}\u{1f}{Family}"),

			Values:vec![
				Row_Text("Family", &Family),
				Row_Text(
					"Fidelity",
					Entry["fidelity"].as_str().expect("fidelity"),
				),
				Row_Text("Oracle", Entry["oracle"].as_str().expect("oracle")),
				Row_Text("Suite", Entry["suite"].as_str().expect("suite")),
				Row_Text("Surface", &Surface),
				Row_Flag("Exact", Entry["exact"].as_bool().expect("exact")),
				Row_Unsigned(
					"Checks",
					Entry["checks"].as_u64().expect("checks"),
				),
				Row_Unsigned(
					"Passed",
					Entry["passed"].as_u64().expect("passed"),
				),
				Row_Unsigned(
					"Failed",
					Entry["failed"].as_u64().expect("failed"),
				),
				Row_Unsigned(
					"Unsupported",
					Entry["unsupported"].as_u64().expect("unsupported"),
				),
				Row_Unsigned("Gaps", Entry["gaps"].as_u64().expect("gaps")),
			],

			Provenance:String::from(
				"Mountain::IPC::ReactorConformance::Report::Export",
			),

			Source_Digest:String::new(),
		});
	}

	let Report = &Manifest["report"];

	let Counts = &Manifest["counts"];

	Rows.push(::Store::Derived::Row::Type {
		Kind:::Store::Derived::Kind::Enum::ReactorConformanceCertificate,

		Key:String::from(LibraryMaintain::Derivation::Conformance::Summary_Key),

		Values:vec![
			Row_Unsigned(
				"CertificateCount",
				Counts["certificates"].as_u64().expect("certificates"),
			),
			Row_Unsigned("Checks", Report["checks"].as_u64().expect("checks")),
			Row_Flag("Exact", Report["exact"].as_bool().expect("exact")),
			Row_Unsigned(
				"ExactCertificateCount",
				Counts["exactCertificates"]
					.as_u64()
					.expect("exactCertificates"),
			),
			Row_Unsigned(
				"ExactSurfaceCount",
				Counts["exactSurfaces"].as_u64().expect("exactSurfaces"),
			),
			Row_List(
				"ExactSurfaces",
				Manifest_Strings(&Manifest["exactSurfaces"]),
			),
			Row_Unsigned("Failed", Report["failed"].as_u64().expect("failed")),
			Row_List("Families", Manifest_Strings(&Manifest["families"])),
			Row_Unsigned(
				"FamilyCount",
				Counts["families"].as_u64().expect("families"),
			),
			Row_Text(
				"Fidelity",
				Report["fidelity"].as_str().expect("fidelity"),
			),
			Row_Unsigned("Gaps", Report["gaps"].as_u64().expect("gaps")),
			Row_Text(
				"Generator",
				Manifest["generator"].as_str().expect("generator"),
			),
			Row_Unsigned("Passed", Report["passed"].as_u64().expect("passed")),
			Row_Unsigned(
				"SchemaVersion",
				Manifest["schemaVersion"].as_u64().expect("schemaVersion"),
			),
			Row_Unsigned("Suites", Report["suites"].as_u64().expect("suites")),
			Row_Unsigned(
				"Unsupported",
				Report["unsupported"].as_u64().expect("unsupported"),
			),
		],

		Provenance:String::from(
			"Mountain::IPC::ReactorConformance::Report::Export",
		),

		Source_Digest:String::new(),
	});

	Rows
}

fn Write_Conformance_Rows(Root:&Path, Manifest:&serde_json::Value) {
	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).expect("fixture store directory");
	}

	::Store::Derived::Publish::Fn(&Store_Path, &Conformance_Rows(Manifest))
		.expect("publish conformance fixture rows");
}

fn Write_Conformance_File(Path:&Path, Text:&str) {
	if let Some(Parent) = Path.parent() {
		std::fs::create_dir_all(Parent).expect("fixture parent");
	}

	std::fs::write(Path, Text).expect("fixture file");
}

#[test]
fn Conformance_Rejects_Inconsistent_Manifest_In_Scratch() {
	let Scratch = std::env::temp_dir().join(format!(
		"maintain-conformance-derivation-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Scratch);

	for Relative in [
		"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report.rs",
		"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report/Export.rs",
		"Substrate/Reactor/Source/Conformance.rs",
		"Substrate/Reactor/Source/Conformance/Certificate.rs",
	] {
		Write_Conformance_File(
			&Scratch.join(Relative),
			"// conformance fixture source\n",
		);
	}

	Write_Conformance_Rows(&Scratch, &Conformance_Manifest());

	let Input = LibraryMaintain::Derivation::Conformance::Input {
		Root:Scratch.clone(),
	};

	let Machine = Machine::New();

	let Valid = Machine
		.Derive::<LibraryMaintain::Derivation::Conformance::Domain>(&Input)
		.expect("valid fixture derive");

	assert!(Valid.Value.Ok(), "problems: {:?}", Valid.Value.Problems);

	assert_eq!(Valid.Value.Certificates, 2);

	assert_eq!(Valid.Value.Exact_Certificates, 1);

	assert_eq!(Valid.Value.Behavioural_Certificates, 1);

	assert_eq!(Valid.Value.Structural_Certificates, 1);

	assert_eq!(Valid.Value.Exact_Surfaces, 1);

	assert_eq!(Valid.Value.Families, 2);

	assert_eq!(Valid.Value.Suites, 2);

	assert_eq!(Valid.Value.Checks, 3);

	assert_eq!(Valid.Value.Passed, 3);

	assert!(Valid.Value.Recorded_Report_Exact);

	assert_eq!(Valid.Value.Recorded_Report_Fidelity, "Exact");

	assert!(Valid.Certificate.Findings.is_empty());

	assert!(Hosted::Certificate::Verify(&Valid.Certificate).is_empty());

	let Emitted = Machine
		.Emit::<LibraryMaintain::Derivation::Conformance::Domain>(&Input)
		.expect("emit fixture certificate");

	assert_eq!(Emitted.Emitted.len(), 1);

	assert!(Emitted.Emitted[0].Changed);

	assert_eq!(
		Emitted.Emitted[0].Path,
		Scratch.join(
			LibraryMaintain::Derivation::Conformance::Certificate_Relative
		)
	);

	let Written = std::fs::read_to_string(&Emitted.Emitted[0].Path)
		.expect("written fixture certificate");

	let Parsed =
		Hosted::Certificate::Parse(&Written).expect("canonical certificate");

	assert_eq!(Parsed, Emitted.Certificate);

	assert_eq!(
		Written,
		LibraryMaintain::Derivation::Conformance::Certificate_Text(
			&Scratch,
			&Emitted.Value
		)
		.expect("rendered fixture certificate")
	);

	let Fresh = Machine
		.Check::<LibraryMaintain::Derivation::Conformance::Domain>(&Input)
		.expect("fresh fixture check");

	assert!(Fresh.iter().all(|Each| !Each.Changed));

	let mut Tampered = Conformance_Manifest();

	Tampered["certificates"][0]["exact"] = serde_json::json!(true);

	Tampered["counts"]["exactCertificates"] = serde_json::json!(99);

	Write_Conformance_Rows(&Scratch, &Tampered);

	let Bad = Machine
		.Derive::<LibraryMaintain::Derivation::Conformance::Domain>(&Input)
		.expect("tampered fixture derive");

	assert!(!Bad.Value.Ok());

	assert!(
		Bad.Value.Problems.iter().any(|Each| {
			Each.contains("structural certificate must never certify Exact")
		}),
		"problems: {:?}",
		Bad.Value.Problems
	);

	assert!(
		Bad.Value
			.Problems
			.iter()
			.any(|Each| Each.contains("exact true disagrees")),
		"problems: {:?}",
		Bad.Value.Problems
	);

	assert!(
		Bad.Value
			.Problems
			.iter()
			.any(|Each| Each.contains("counts-exact-certificates")),
		"problems: {:?}",
		Bad.Value.Problems
	);

	assert_ne!(Bad.Key, Valid.Key);

	assert_eq!(Bad.Certificate.Findings.len(), Bad.Value.Problems.len());

	assert!(Bad.Certificate.Findings.iter().all(|Each| {
		Each.Severity == Hosted::Derivation::Severity::Error
			&& Each.Code == "conformance-manifest"
	}));

	let Problems = Hosted::Certificate::Verify(&Bad.Certificate);

	assert!(
		Problems.iter().any(|Each| Each.Code == "conformance-manifest"),
		"problems: {Problems:?}"
	);

	let Stale = Machine
		.Check::<LibraryMaintain::Derivation::Conformance::Domain>(&Input)
		.expect("stale fixture check");

	assert!(
		Stale.iter().any(|Each| Each.Changed),
		"changed manifest must make the certificate stale"
	);

	// Spellings that differ only in ASCII letter case are one canonical
	// (surface, family) group; a second row for the same group is rejected.
	let mut Case_Variant = Conformance_Manifest();

	Case_Variant["certificates"]
		.as_array_mut()
		.expect("certificates array")
		.push(serde_json::json!({
			"checks": 1,
			"exact": false,
			"failed": 0,
			"family": "routing",
			"fidelity": "Unverified",
			"gaps": 0,
			"oracle": "Structural",
			"passed": 1,
			"suite": "Routing::Policy",
			"surface": "routing::beta",
			"unsupported": 0
		}));

	Case_Variant["counts"]["certificates"] = serde_json::json!(3);

	Case_Variant["counts"]["families"] = serde_json::json!(3);

	Case_Variant["families"] =
		serde_json::json!(["Routing", "State", "routing"]);

	Case_Variant["report"]["checks"] = serde_json::json!(4);

	Case_Variant["report"]["passed"] = serde_json::json!(4);

	Case_Variant["report"]["suites"] = serde_json::json!(3);

	Write_Conformance_Rows(&Scratch, &Case_Variant);

	let Case_Variant_Bad = Machine
		.Derive::<LibraryMaintain::Derivation::Conformance::Domain>(&Input)
		.expect("case-variant fixture derive");

	assert!(!Case_Variant_Bad.Value.Ok());

	assert!(
		Case_Variant_Bad.Value.Problems.iter().any(|Each| {
			Each.contains(
				"certificates[2] (routing::beta / routing): duplicate (surface, family) certificate row"
			)
		}),

		"problems: {:?}",

		Case_Variant_Bad.Value.Problems
	);

	let _ = std::fs::remove_dir_all(&Scratch);
}

#[test]
fn Catalog_Ledger_Projection_Matches_Generation_Ledger() {
	let Root = root();

	let Projection = Catalog::Ledger_JSON();

	let Rows =
		Projection["Artifacts"].as_array().expect("projection artifacts array");

	assert_eq!(
		Rows.len(),
		Catalog::All().len(),
		"one projected ledger row per catalog domain"
	);

	for Each in Catalog::All() {
		let Row =
			Rows.iter().find(|Row| Row["ID"] == Each.Ledger.ID).unwrap_or_else(
				|| panic!("missing projection row {}", Each.Ledger.ID),
			);

		assert_eq!(Row["Producer"], Each.Ledger.Producer);

		assert_eq!(Row["Policy"], Each.Ledger.Policy);
	}

	let Findings = Catalog::Ledger_Findings(&Root);

	assert!(
		Findings.is_empty(),
		"generation ledger mirrors the catalog projection: {Findings:?}"
	);

	// A scratch ledger that lacks the catalog rows is reported per domain.
	let Scratch = std::env::temp_dir()
		.join(format!("land-catalog-ledger-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Scratch);

	let Model = Scratch.join("Element/Maintain/Model");

	std::fs::create_dir_all(&Model).expect("scratch model");

	std::fs::write(
		Model.join("Generation.json"),

		"{\"Schema\":\"Land.Generation/1\",\"Generators\":[],\"Artifacts\":[{\"ID\":\"Maintain.Template\"}]}\n",
	)
	.expect("scratch ledger");

	let Missing = Catalog::Ledger_Findings(&Scratch);

	let Missing_Rows =
		Missing.iter().filter(|Each| Each.Code == "LedgerRowMissing").count();

	let Expected_Missing_Rows = LibraryMaintain::Registry::Generators().len()
		+ LibraryMaintain::Registry::Derivations().len()
		+ LibraryMaintain::Registry::Other_Artifacts().len()
		- 1;

	assert_eq!(
		Missing_Rows, Expected_Missing_Rows,
		"every registry generator, derivation and other artifact except the \
		 one present row is reported missing from the scratch ledger"
	);

	assert!(
		Missing_Rows >= Catalog::All().len(),
		"every catalog domain is reported missing from the scratch ledger"
	);

	assert!(
		Missing.iter().any(|Each| Each.Code == "LedgerSectionDrift"),
		"missing ledger sections are reported as drift"
	);

	let _ = std::fs::remove_dir_all(&Scratch);
}

#[test]
fn Reactor_Descriptors_Derive_Canonical_Metadata_And_All_Checks_Pass() {
	use LibraryMaintain::Derivation::ReactorDescriptors;

	let Root = root();

	let Derivation_Machine = Machine::New();

	let First = Derivation_Machine
		.Derive::<ReactorDescriptors::Domain>(&ReactorDescriptors::Input::New(
			Root.clone(),
		))
		.expect("reactor descriptors derive");

	assert_eq!(First.Cache, Cache::Computed);

	assert!(First.Key.Is_Canonical());

	assert_eq!(First.Certificate.Domain, ReactorDescriptors::Domain_ID);

	assert_eq!(First.Certificate.Generator, ReactorDescriptors::Generator);

	assert_eq!(First.Certificate.Policy, "DirectiveOnly");

	assert!(First.Findings.is_empty(), "findings: {:?}", First.Findings);

	assert!(
		First.Value.Problems.is_empty(),
		"problems: {:?}",
		First.Value.Problems
	);

	assert_eq!(First.Value.Checks.len(), 14);

	assert!(
		First.Value.Checks.iter().all(|Each| Each.Level == "pass"),
		"checks: {:?}",
		First.Value.Checks
	);

	let Tables = &First.Value.Tables;

	assert_eq!(Tables.len(), 2);

	assert_eq!(Tables[0].Name, "ReactorCommands");

	assert_eq!(Tables[0].Row_Count, 12);

	assert_eq!(Tables[0].Rows.len(), 12);

	assert_eq!(Tables[1].Name, "ReactorDomainCommands");

	assert_eq!(Tables[1].Row_Count, 161);

	assert_eq!(Tables[1].Rows.len(), 161);

	// Derived columns come from the canonical channel table and naming policy,
	// not from a mirrored expected array.
	let Commands = Tables[1]
		.Rows
		.iter()
		.find(|Each| Each.Wire == "commands:execute")
		.expect("commands:execute derived");

	assert_eq!(Commands.Channel, "CommandsExecute");

	assert_eq!(Commands.Lane, "High");

	assert_eq!(Commands.Capability, "commands.execute");

	assert_eq!(Commands.Feature_Gate, "ReactorDomainCommands");

	assert_eq!(Commands.Fallback, "Legacy");

	assert_eq!(Commands.Result, "JSON");

	assert_eq!(Commands.Cancel, "None");

	assert_eq!(Commands.Context, "Runtime");

	assert_eq!(Commands.Contract, "Request");

	assert_eq!(Commands.Args.len(), 1);

	assert_eq!(Commands.Args[0].Source, "Positional(0)");

	let Read = Tables[0]
		.Rows
		.iter()
		.find(|Each| Each.Wire == "file:readFile")
		.expect("file:readFile derived");

	assert_eq!(Read.Channel, "FileReadFile");

	assert_eq!(Read.Lane, "High");

	assert_eq!(Read.Capability, "file.read");

	assert_eq!(Read.Feature_Gate, "ReactorCommands");

	assert_eq!(Read.Context, "");

	assert_eq!(Read.Contract, "");

	let Clone = Tables[0]
		.Rows
		.iter()
		.find(|Each| Each.Wire == "file:cloneFile")
		.expect("file:cloneFile derived");

	assert_eq!(Clone.Capability, "file.clone");

	assert_eq!(Clone.Lane, "Normal");

	// A second derive is a memory hit with the same key and certificate.
	let Cached = Derivation_Machine
		.Derive::<ReactorDescriptors::Domain>(&ReactorDescriptors::Input::New(
			Root,
		))
		.expect("cached derive");

	assert_eq!(Cached.Cache, Cache::Memory);

	assert_eq!(Cached.Key, First.Key);

	assert_eq!(Cached.Certificate, First.Certificate);
}

// --- Incremental fingerprint/digest acceleration parity (no env mutation;
// cache stays opt-in) ---

#[test]
fn FactKeys_Fingerprint_Equals_Manual_Raw_Concatenation() {
	use Hosted::Derivation::Domain as DerivationDomain;

	let Root = root();

	let Input = FactKeys::Input { Root:Root.clone() };

	let Fp = <FactKeys::Domain as DerivationDomain>::Fingerprint(&Input)
		.expect("fact-keys fingerprint");

	let Protocol = Store::Upstream::VSCodeProtocol::Canonical_Text(
		&Root.join("Target").join("Knowledge.redb"),
	)
	.expect("protocol fact");

	let Route = std::fs::read(Root.join(
		LibraryMaintain::Derive::FactKeys::Constants::LanguageRouteSource,
	))
	.expect("language route source");

	let mut Expected = Hosted::Derivation::Fingerprint::New();

	Expected.Text(<FactKeys::Domain as DerivationDomain>::ID);

	Expected.Text(<FactKeys::Domain as DerivationDomain>::VERSION);

	Expected.Bytes(Protocol.as_bytes());

	Expected.Bytes(&Route);

	// Called directly (outside a Machine fingerprint scope) the domain helper
	// always returns the raw bytes, whether or not the opt-in cache is on.
	assert_eq!(Fp.As_Bytes(), Expected.As_Bytes());

	let Machine = Machine::New();

	let Key =
		Machine.Key_Of::<FactKeys::Domain>(&Input).expect("fact-keys key");

	assert_eq!(
		Key,
		Hosted::Derivation::Key::Of(&[
			Hosted::Derivation::MachineVersion.as_bytes(),
			<FactKeys::Domain as DerivationDomain>::ID.as_bytes(),
			<FactKeys::Domain as DerivationDomain>::VERSION.as_bytes(),
			Expected.As_Bytes(),
		])
	);
}

#[test]
fn KnowledgeDCE_Digests_Only_Equals_Full_Ingest() {
	let Root = root();

	let Full =
		LibraryMaintain::KnowledgeDCE::Ingest::Fn(&Root).expect("full ingest");

	let Only = LibraryMaintain::KnowledgeDCE::Ingest::Digests_Only(&Root)
		.expect("digest-only ingest");

	assert_eq!(Only, Full.Digests);

	assert_eq!(
		LibraryMaintain::KnowledgeDCE::Contract::Fingerprint_Of(&Only)
			.As_Bytes(),
		LibraryMaintain::KnowledgeDCE::Contract::Fingerprint_Of(&Full.Digests)
			.As_Bytes()
	);
}
