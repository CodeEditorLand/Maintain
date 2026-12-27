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
//! - `KnowledgeDce_Domain_Matches_Run_In_Memory`: the typed adapter output
//!   matches `KnowledgeDce::Run::Fn(Write:false)` and reuses on the second
//!   call.
//! - `ServiceGraph_Domain_Returns_Typed_Result_And_Reuses`: the typed
//!   `Result::Struct` summary/findings match the direct `ServiceGraph::Derive`
//!   call, the certificate stamps canonical provenance (generator, regen,
//!   policy, findings and summary metadata) and the second call is a memory
//!   hit.
//! - `Catalog_Rows_Expose_Emit_Check_And_Find` and
//!   `Catalog_Emit_And_Check_Validator_Domain_Has_No_Artifacts`: every row
//!   resolves by id, unknown ids return `None`, and a validator-row domain
//!   emits/checks an empty artifact list.
//! - `Provenance_And_Tools_Domains_Stamp_Canonical_Certificates`: the
//!   `tools.build-config`, `tools.nls` and `Maintain.Provenance` domains stamp
//!   generator, regeneration command, policy, invariant and metadata fields.
//! - `FeatureMatrix_Provenance_Equals_Rendered_Canonical_Certificate`: the
//!   rendered `Certificate.json` parses to exactly `Outcome.Certificate` and
//!   passes `Hosted::Certificate::Verify`.
//!
//! ## Limits
//!
//! - No test writes repository artifacts; the persistent-cache case writes only
//!   under the OS temp directory and removes it. The KnowledgeDce and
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
	KnowledgeDce,
	ServiceGraph as ServiceGraphDerivation,
};

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

#[test]
fn Catalog_Registers_All_Domains_And_Is_Valid() {
	let Ids:Vec<&str> = Catalog::All().iter().map(|Each| Each.Id).collect();

	assert_eq!(
		Ids,
		vec![
			"Maintain.FactKeys",
			"Maintain.KnowledgeDce",
			"Maintain.ServiceGraph",
			"Maintain::FeatureMatrix",
			"Store.Freeze.Platform",
			"tools.tauri-surface",
			"tools.build-config",
			"tools.nls",
			"Maintain.Provenance",
			"Maintain.RestFacts",
			"Maintain.ContributionGraph",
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
	assert_eq!(First.Value.Scm, Direct.Scm);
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
	assert_eq!(Second.Value.Scm, First.Value.Scm);
	assert_eq!(Second.Value.Language, First.Value.Language);

	let _ = std::fs::remove_dir_all(&CacheDir);
}

#[test]
fn KnowledgeDce_Domain_Matches_Run_In_Memory() {
	let Root = root();

	let Direct = LibraryMaintain::KnowledgeDce::Run::Fn(
		&Root,
		&LibraryMaintain::KnowledgeDce::Run::Options {
			Write:false,
			Services:true,
		},
	)
	.expect("direct run");

	let Machine = Machine::New();
	let Input = KnowledgeDce::Input { Root:Root.clone() };

	let First =
		Machine.Derive::<KnowledgeDce::Domain>(&Input).expect("domain derive");

	assert_eq!(First.Cache, Cache::Computed);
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

	let Second =
		Machine.Derive::<KnowledgeDce::Domain>(&Input).expect("cached derive");

	assert_eq!(Second.Cache, Cache::Memory);
	assert_eq!(Second.Key, First.Key);
	assert_eq!(Second.Value.Plan, First.Value.Plan);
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
	assert_eq!(First.Certificate.Invariants[0].Id, "Findings");

	let Second = Machine
		.Derive::<ServiceGraphDerivation::Domain>(&Input)
		.expect("cached derive");

	assert_eq!(Second.Cache, Cache::Memory);
	assert_eq!(Second.Key, First.Key);
}

#[test]
fn Catalog_Rows_Expose_Emit_Check_And_Find() {
	let Ids = Catalog::Ids();

	assert_eq!(Ids.len(), 11);

	for Id in &Ids {
		let Entry = Catalog::Find(Id).unwrap_or_else(|| panic!("missing {Id}"));

		assert_eq!(Entry.Id, *Id);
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
	assert_eq!(Build.Certificate.Invariants[0].Id, "Checks");
	assert!(Build.Certificate.Metadata.contains_key("Checks"));
	assert!(Build.Certificate.Metadata.contains_key("Rows"));

	let Scratch = std::env::temp_dir()
		.join(format!("maintain-nls-derivation-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Scratch);

	std::fs::create_dir_all(Scratch.join("out")).expect("scratch dir");

	let Nls = Machine::New()
		.Derive::<LibraryMaintain::Tools::Derive::NlsDomain>(
			&LibraryMaintain::Tools::Derive::NlsInput {
				Root:Scratch.clone(),
				Locale:None,
				Directories:vec![Scratch.join("out")],
			},
		)
		.expect("nls derive");

	assert_eq!(Nls.Certificate.Schema, "Land.Certificate/1");
	assert_eq!(Nls.Certificate.Generator, "Maintain Tools Nls");
	assert_eq!(Nls.Certificate.Policy, "DirectiveOnly");
	assert!(!Nls.Certificate.Regen.is_empty());
	assert_eq!(Nls.Certificate.Findings, Nls.Findings);
	assert_eq!(Nls.Certificate.Invariants.len(), 1);
	assert_eq!(Nls.Certificate.Invariants[0].Id, "Checks");
	assert!(Nls.Certificate.Metadata.contains_key("Rows"));

	let _ = std::fs::remove_dir_all(&Scratch);

	let Manifest = Machine::New()
		.Derive::<LibraryMaintain::Provenance::Domain::Domain>(
			&LibraryMaintain::Provenance::Domain::Input { Root:Root.clone() },
		)
		.expect("provenance derive");

	assert_eq!(Manifest.Certificate.Schema, "Land.Certificate/1");
	assert_eq!(Manifest.Certificate.Generator, "Maintain Provenance");
	assert_eq!(Manifest.Certificate.Policy, "CheckedIn");
	assert!(!Manifest.Certificate.Regen.is_empty());
	assert_eq!(Manifest.Certificate.Outputs.len(), 1);
	assert_eq!(
		Manifest.Certificate.Outputs[0].Path,
		"Element/Maintain/Model/Provenance.json"
	);
	assert_eq!(Manifest.Certificate.Outputs[0].Policy, "CheckedIn");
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

	let Text = LibraryMaintain::FeatureMatrix::Matrix::Certificate_Json(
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
		Outcome.Value.Gaps.iter().map(|Each| Each.Id.as_str()).collect();

	Unique.sort();

	Unique.dedup();

	assert_eq!(Parsed.Findings.len(), Unique.len());

	let Problems = Hosted::Certificate::Verify(&Parsed);

	assert!(Problems.is_empty(), "certificate problems: {Problems:?}");
}
