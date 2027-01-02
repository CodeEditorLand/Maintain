//! # LibraryMaintain::Test::Derivation: shared-domain catalog, parity and caching
//!
//! ## Contract
//!
//! - `Catalog_Registers_All_Domains_And_Is_Valid`: every wired adapter appears
//!   once with a non-empty version/description and a canonical id, and
//!   `Catalog::Validate` reports no structural findings.
//! - `FactKeys_Domain_Matches_Compute_And_Reuses`: the typed domain output is
//!   byte-identical to `DeriveFactKeys::FactKeys::Compute::Fn`, the leaf key
//!   equals its input key, and the second call is a memory hit.
//! - `FactKeys_Persistent_Cache_Roundtrips_Typed_Output`: a second machine over
//!   the same scratch `FileStore` returns the typed output from disk.
//! - `KnowledgeDCE_Domain_Matches_Run_In_Memory`: the typed adapter output
//!   matches `KnowledgeDCE::Run::Fn(Write:false)`, the engine certificate
//!   equals the parsed canonical certificate, one input value ingests the
//!   sources exactly once across `Fingerprint` + `Derive`, the typed output
//!   round-trips through `Encode`/`Decode`, and the second call is a memory
//!   hit.
//! - `ServiceGraph_Domain_Returns_Typed_Result_And_Reuses`: the typed
//!   `Result::ServiceGraphResultRow` summary/findings match the direct
//!   `ServiceGraph::Derive` call, the certificate stamps canonical provenance
//!   (generator, regen, policy, findings and summary metadata), the typed
//!   result round-trips through `Encode`/`Decode` and the second call is a
//!   memory hit.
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

fn root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

#[test]
fn Catalog_Registers_All_Domains_And_Is_Valid() {
	let IDs: Vec<&str> = Catalog::All().iter().map(|Each| Each.ID).collect();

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

	let Input = FactKeys::Input { Root: Root.clone() };

	let Direct =
		DeriveFactKeys::FactKeys::Compute::Fn(&Root).expect("direct compute");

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

	let CacheDir =
		TestSupport::Scratch::Dir::Fn("maintain-derivation", "cache");

	let Store: Arc<dyn Store> = Arc::new(FileStore::New(CacheDir.clone()));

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
			Write: false,
			Services: true,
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
		Root: Root.clone(),

		Options: ::ServiceGraph::Options::ServiceGraphOptionsRow::default(),
	};

	let Direct = ::ServiceGraph::Derive::Fn(&Input).expect("direct derive");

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
		Root: Root.clone(),

		Options: ::ServiceGraph::Options::ServiceGraphOptionsRow::default(),
	};

	let CacheDir = TestSupport::Scratch::Dir::Fn(
		"maintain-servicegraph-derivation",
		"cache",
	);

	let Store: Arc<dyn Store> = Arc::new(FileStore::New(CacheDir.clone()));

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

	assert!(!IDs.is_empty());

	assert_eq!(IDs.len(), GeneratorRegistry::Derivation::Derivations::Fn().len());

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
		.Derive::<LibraryMaintain::Tools::Derive::BuildConfigurationDomain>(
			&LibraryMaintain::Tools::Derive::BuildConfigurationInput {
				Root: Root.clone(),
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

	let Scratch =
		TestSupport::Scratch::Dir::Fn("maintain-nls-derivation", "tree");

	std::fs::create_dir_all(Scratch.join("out")).expect("scratch dir");

	let NLS = Machine::New()
		.Derive::<LibraryMaintain::Tools::Derive::NLSDomain>(
			&LibraryMaintain::Tools::Derive::NLSInput {
				Root: Scratch.clone(),
				Locale: None,
				Directories: vec![Scratch.join("out")],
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
			&LibraryMaintain::Provenance::Domain::Input { Root: Root.clone() },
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

	let mut Unique: Vec<&str> =
		Outcome.Value.Gaps.iter().map(|Each| Each.ID.as_str()).collect();

	Unique.sort();

	Unique.dedup();

	assert_eq!(Parsed.Findings.len(), Unique.len());

	let Problems = Hosted::Certificate::Verify(&Parsed);

	assert!(Problems.is_empty(), "certificate problems: {Problems:?}");
}

fn Catalog_Ledger_Projection_Matches_Generation_Ledger() {
	assert_eq!(
		Catalog::All().len(),
		::GeneratorRegistry::Derivation::Derivations::Fn().len(),
		"one catalog entry per registered derivation domain"
	);

	let Published = LibraryMaintain::Registry::Projection::Rows();

	let Findings =
		LibraryMaintain::Registry::Drift::Findings_From::Fn(&Published);

	assert!(
		Findings.is_empty(),
		"published generation-ledger rows mirror the registry projection: \
		 {Findings:?}"
	);

	// A published row vector missing one generator row reports that row.
	let mut Truncated = Published.clone();

	Truncated.retain(|Each| Each.Key != "Generator/Maintain.Codegen.Product");

	let Missing =
		LibraryMaintain::Registry::Drift::Findings_From::Fn(&Truncated);

	let Missing_Rows =
		Missing.iter().filter(|Each| Each.Code == "LedgerRowMissing").count();

	assert_eq!(
		Missing_Rows, 1,
		"the one removed generator row is reported missing: {Missing:?}"
	);

	assert!(
		Missing.iter().any(|Each| {
			Each.Code == "LedgerRowMissing"
				&& Each.Subject.as_deref() == Some("Maintain.Codegen.Product")
		}),
		"the missing finding names the removed generator row: {Missing:?}"
	);

	// A published row vector missing the header reports section drift.
	let mut No_Header = Published.clone();

	No_Header.retain(|Each| Each.Key != "Header");

	let Section =
		LibraryMaintain::Registry::Drift::Findings_From::Fn(&No_Header);

	assert!(
		Section.iter().any(|Each| Each.Code == "LedgerSectionDrift"),
		"a missing ledger header is reported as section drift: {Section:?}"
	);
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

	assert_eq!(First.Value.Checks.len(), 2);

	assert!(
		First.Value.Checks.iter().all(|Each| Each.Level == "pass"),
		"checks: {:?}",
		First.Value.Checks
	);

	assert!(
		First.Value.Checks.iter().any(|Each| {
			Each.Check == "IPC::Descriptor.Validate"
				&& Each.Level == "pass"
		}),
		"checks: {:?}",
		First.Value.Checks
	);

	assert!(
		First.Value.Checks.iter().any(|Each| {
			Each.Check == "ReactorSchema.CanonicalProjection"
				&& Each.Level == "pass"
		}),
		"checks: {:?}",
		First.Value.Checks
	);

	let Tables = &First.Value.Tables;

	assert_eq!(Tables.len(), 2);

	assert_eq!(Tables[0].Name, "ReactorCommands");

	assert_eq!(Tables[0].Row_Count, 12);

	assert_eq!(Tables[0].Rows.len(), 12);

	assert_eq!(Tables[1].Name, "ReactorDomainCommands");

	assert_eq!(Tables[1].Row_Count, 158);

	assert_eq!(Tables[1].Rows.len(), 158);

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

	let Input = FactKeys::Input { Root: Root.clone() };

	let Fp = <FactKeys::Domain as DerivationDomain>::Fingerprint(&Input)
		.expect("fact-keys fingerprint");

	let Protocol = ::Store::Upstream::VSCodeProtocol::Canonical_Text(
		&Root.join("Target").join("Knowledge.redb"),
	)
	.expect("protocol fact");

	let Route = std::fs::read(
		Root.join(DeriveFactKeys::FactKeys::Constants::LanguageRouteSource),
	)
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

	let Only = Generator::KnowledgeDCE::Digest::Digests_Only(&Root)
		.expect("digest-only ingest");

	assert_eq!(Only, Full.Digests);

	assert_eq!(
		Generator::KnowledgeDCE::Contract::Fingerprint_Of(&Only).As_Bytes(),
		Generator::KnowledgeDCE::Contract::Fingerprint_Of(&Full.Digests)
			.As_Bytes()
	);
}

use ::Store::Derived;
