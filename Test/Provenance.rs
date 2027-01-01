//! # Test::Provenance: generated-artifact provenance, digests and freshness
//!
//! ## Contract
//!
//! - `ManifestCoversEveryLedgerRow`: the checked-in manifest is built from
//!   every non-retired generator and every declared artifact row, with real
//!   metadata and canonical digests.
//! - `DigestsAreRealSHA256`: file, directory, glob and symbolic classification
//!   follow the documented canonical forms and a known SHA-256 vector.
//! - `CheckReportsStaleDriftedMissingAndHeaderFindings`: a fresh scratch tree
//!   passes; an input change is `StaleInput`, an output change is
//!   `DriftedOutput`, a removed output is `MissingOutput`, a wrong banner is
//!   `HeaderMismatch`, and every finding carries the row's regeneration
//!   command.
//! - `HostedProvenanceParsesVersionedBanners`: the shared banner parser and
//!   matcher accept unversioned banners and require the exact version when a
//!   banner carries one.
//! - `ProvenanceDomainIsCatalogued`: the shared derivation catalog lists
//!   `Maintain.Provenance`.
//! - `EveryDeclaredStoreSelectorResolvesToARealTableDigest`: every declared
//!   `Target/Knowledge.redb#<Section>` ledger input resolves to a real 64-hex
//!   table digest instead of `Missing`.
//! - `StoreSelectorsDigestTheirTypedTableRows`: every typed `Store` family
//!   selector resolves to its table's canonical JSON row digest and changes
//!   `Declared_Inputs_Digest` when that table changes; another plan row leaves
//!   `Build.Plan.Editor` unchanged.
//! - `DriftVerifyWithResolvesStoreSectionCertificateRows`: canonical
//!   `Drift::Verify` reports store-backed section inputs as missing, while
//!   `Drift::Verify_With` with `Resolve_Certificate_Row` verifies the
//!   contribution tables and their typed section digests.
//! - `ShardMerkleRootsAndVerificationReuseUnchangedShardOutcomes`: per-shard
//!   Merkle roots are deterministic and ordered; uncached per-shard
//!   verification equals `Store::Shard::Verify`; unchanged shards replay cached
//!   passes in the shared `Validate::Incremental` Outcomes ledger; a changed
//!   shard recomputes alone, a failed outcome is never recorded, and resealing
//!   restores the pass.
//! - `CertificateShardDigestTracksOnlyReferencedShardRoots`: certificate shard
//!   digests include only referenced shard roots, so a change in one shard
//!   invalidates only certificates referencing it.
//! - `CertificateOutcomeCacheFoldsPerShardMerkleRoots`: the Maintain
//!   certificate outcome cache key folds the per-shard Store::Shard Merkle
//!   roots; a change in another shard reuses the cached pass, a sibling table
//!   in the same shard recomputes and records a new key, a stale referenced
//!   section fails without recording, restoring the section replays the cached
//!   pass, and full-store Verify equivalence holds. The same test asserts the
//!   process-local `Performance::Metrics::Certificate` collector
//!   (hit/miss/recheck/recorded), `Performance::Metrics::Build` `Verification`
//!   shard roots/certificate outcome rows/JSONL lines (including 13
//!   `kind=shard-root` sub-row lines and one `kind=certificate-row` line for
//!   Cert.json), and `Provenance::Shard::Report_JSON` /
//!   `Validate::Certificate::Outcomes_JSON`.
//! - `ShardProvenanceGateCheckAndVerificationMetricsAreObservable`: the
//!   `ShardProvenanceCheck` Gate::Checks row verifies a sealed store, fails on
//!   an unsealed shard, is selected by changed Store/Shard and shard-table
//!   files, changed `Target/Knowledge.redb#<Section>` selectors, the declared
//!   Provenance/Shard and Gate/Checks sources, and explicit `--Shard Contract`;
//!   `Validate::Shard::Of_Gate`/`Of_Path` map the row and shard files to all
//!   shards, `Active_Names`/`Removed` follow the closed taxonomy, and
//!   `Performance::Metrics::Verification_Sample` exposes per-shard roots and
//!   `Maintain.Provenance.Shard.<Shard>` hit/miss/recomputed rows, with 13
//!   `kind=shard-root` JSONL sub-row lines and `kind=certificate-row` count
//!   matching any process collector snapshot.
//! - `ShardProvenanceReportsHandleAbsentAndUnreadableStore`: absent store
//!   projects empty roots/outcomes without an error key and keeps a recorded
//!   collector in `Report_JSON`; an unreadable store makes `Snapshot`/`Roots`
//!   fail and adds the additive `error` key with empty `root_all`/`shards` to
//!   `Roots_JSON`/`Report_JSON`/`Verify_JSON` (plus empty outcome arrays in
//!   `Report_JSON`) while `ShardProvenanceCheck` refuses it; `Report_JSON`
//!   still projects the process-local certificate collector beside the error.
//! - `CertificateOutcomeRecheckBypassesCacheAndCollectorRecordsBypass`: the
//!   recheck environment bypass records `Rechecks` without hits/misses/records
//!   or a ledger row; the next normal run misses, records a pass and the third
//!   run hits.
//! - `WatchAndPipelineReportImpactAlignsWithShardAndCertificateProjections`:
//!   Watch/Pipeline reports carrying Impact plus Shard_Provenance and
//!   Certificate_Outcomes project all three keys in JSON and emit exactly one
//!   `kind=shard-provenance`, one `kind=certificate-outcomes` and (Watch) one
//!   `kind=impact` JSONL line beside the savings/watch summary keys, so
//!   Regenerate can rely on the Pipeline report's canonical JSONL without
//!   duplicating lines; `Performance::Metrics::Pipeline_Row::From_Report`
//!   preserves the same Shard_Provenance/Certificate_Outcomes snapshots and
//!   `Performance::Command::Pipeline_Row_Detail_Text` emits
//!   pipeline/pipeline-savings plus the pipeline-shard-provenance-error line
//!   for the unreadable fixture, and `Pipeline_Row_Text` emits the
//!   pipeline-impact, pipeline-shard-provenance and
//!   pipeline-certificate-outcomes lines in order without fabricating a
//!   pipeline-verification-prune line when prune is None;
//!   Performance::Metrics::Render_JSONL emits the kind=pipeline row carrying
//!   Shard_Provenance/Certificate_Outcomes (with the error marker), plus
//!   pipeline-savings and one each of pipeline-impact,
//!   pipeline-shard-provenance and pipeline-certificate-outcomes (no
//!   pipeline-verification-prune when prune is None) with the shard/cert
//!   payloads preserved.
//! - `PerformanceMetricsFoldRetiredShardStageRowsWithEmptyRoot`: a
//!   `Maintain.Provenance.Shard.<Retired>` stage row with no current Store root
//!   folds into a Shard_Provenance row with an empty Root, correct
//!   runs/misses/recomputed/wall totals and a JSONL shard-provenance line, and
//!   `Performance::Command::Stage_Row_Detail_Text` emits stage-detail/stage-why
//!   lines for that shard stage row.
//! - `PerformanceMetricsProjectFailedCertificateOutcomeRows`: a failed
//!   `Maintain.Validate.Certificate` outcome row (Passed=false, Miss) projects
//!   into Certificate_Outcomes with Failed=1/Passed=0/Misses=1 and a JSONL
//!   certificate-outcome line carrying Passed=false.
//! - `ProvenanceCheckCertificateOutcomeStaysUnrecordedUnderBypass`: a valid
//!   provenance certificate check under an active Full/Release bypass scope
//!   produces no findings and records no Maintain.Provenance.Certificate
//!   outcome (pool workers inherit the bypass); the next normal cached check
//!   records exactly one passing outcome.
//! - `PipelineRowDetailTextProjectsShardRootsOutcomesAndCertificateCollectors`:
//!   non-empty Shard_Provenance/Certificate_Outcomes snapshots render
//!   root-all/root/shard-outcome/certificate-outcome/cache/collector detail
//!   lines with two certificate-outcome lines (one from each snapshot) and
//!   exact counts from the JSON objects; Performance::Metrics::Render_JSONL
//!   emits the matching additive per-row kinds (pipeline-shard-root/outcome,
//!   pipeline-certificate-outcome x2, pipeline-certificate-cache/cache-row,
//!   pipeline-certificate-collector/collector-row) beside the aggregate lines.
//!
//! ## Limits
//!
//! - Digest freshness proves bytes did not change since the manifest was
//!   written; semantic invariants stay with each generator's own check.
//!
//! Because: the provenance manifest is only trustworthy if its digests are
//! real and every stale, drifted, missing or mis-bannered output is reported
//! with the exact command that fixes it.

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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use LibraryMaintain::Provenance;

fn Scratch(Name: &str) -> PathBuf {
	TestSupport::Scratch::Dir::Fn("land-provenance", Name)
}

fn Write(Path: &Path, Text: &str) {
	let Parent = Path.parent().expect("parent directory");

	let Name = Path.file_name().expect("file name").to_string_lossy();

	TestSupport::Scratch::Write::Fn(Parent, &Name, Text);
}

fn Ledger(Root: &Path) -> LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
	Write(&Root.join("Element/Test/Source.rs"), "// test source\n");

	Write(&Root.join("Element/Test/Input.txt"), "input-v1\n");

	Write(
		&Root.join("Element/Test/Output.rs"),
		"// Generated by Test Producer (v1.0.0); do not edit.\n\
		 pub const VALUE:&str = \"v1\";\n",
	);

	LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Schema: String::from("Land.Generation/1"),

		Owners: vec![
			LibraryMaintain::Registry::Ledger::Owner::LedgerOwnerRow {
				Name: String::from("Test"),

				Root: String::from("Element/Test"),

				Provides: vec![String::from("Test")],
			},
		],

		Generators: vec![
			LibraryMaintain::Registry::Ledger::Row::LedgerRowRow {
				ID: String::from("Test.Generator"),

				Owner: String::from("Test"),

				Producer: String::from("Test Producer"),

				Source: String::from("Element/Test/Source.rs"),

				Version: String::from("1.0.0"),

				Schema: String::from("Land.Test/1"),

				Certificate: String::new(),

				Regen: String::from("cargo run -q -p Maintain -- Test"),

				Policy: String::from("CheckedIn"),

				CertificatePolicy: String::from("GateOnly"),

				Status: String::from("Legacy"),

				Model: String::from("test model"),

				Inputs: vec![String::from(
					"Element/Test/Input.txt (test annotation)",
				)],

				Outputs: vec![String::from("Element/Test/Output.rs")],

				Renderer: String::from("Raw"),

				Effect: String::from("test effect"),

				Gate: String::from("TestGate"),

				..Default::default()
			},
		],

		..Default::default()
	}
}

#[test]
fn ManifestCoversEveryLedgerRow() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.expect("Element directory")
		.parent()
		.expect("Land root")
		.to_path_buf();

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	assert_eq!(Manifest.Schema, "Land.Provenance/1");

	assert_eq!(Manifest.Digest, "sha256");

	let Live = Ledger
		.Generators
		.iter()
		.filter(|Each| Each.Status != "Retired")
		.count();

	assert_eq!(Manifest.Generators.len(), Live);

	assert_eq!(Manifest.Artifacts.len(), Ledger.Artifacts.len());

	for Each in Manifest.Generators.iter().chain(Manifest.Artifacts.iter()) {
		assert!(!Each.ID.is_empty(), "entry id");

		assert!(!Each.Producer.is_empty(), "{} producer", Each.ID);

		assert!(!Each.Version.is_empty(), "{} version", Each.ID);

		assert!(!Each.Schema.is_empty(), "{} schema", Each.ID);

		assert!(!Each.Regen.is_empty(), "{} regen", Each.ID);

		assert!(
			::Generator::Provenance::Contract::Policy_Allowed(&Each.Policy),

			"{} policy {}",

			Each.ID,

			Each.Policy
		);

		for Row in Each.Inputs.iter().chain(Each.Outputs.iter()) {
			if Row.Kind == "Symbolic" || Row.Kind == "Missing" {
				assert!(
					Row.SHA256.is_empty(),

					"{} has no invented digest",

					Each.ID
				);
			} else {
				assert_eq!(
					Row.SHA256.len(),

					64,

					"{} {} is a SHA-256 hex digest",

					Each.ID,

					Row.Path
				);

				assert!(
					Row.SHA256.chars().all(|Each| {
						Each.is_ascii_hexdigit() && !Each.is_ascii_uppercase()
					}),

					"{} {} lowercase hex",

					Each.ID,

					Row.Path
				);
			}
		}
	}

	for ID in [
		"Maintain.Derive.FactKeys",

		"Maintain.KnowledgeDCE",

		"Maintain.Template",

		"Maintain.Tools.TauriSurface",

		"Maintain.FeatureMatrix",

		"Rest.Fact.TauriConfig",

		"Maintain.ContributionGraph",

		"Maintain.ServiceGraph",

		"Store.Freeze.Platform",

		"tools.build-config",

		"tools.nls",

		"Maintain.Provenance",

		"Maintain.RestFacts",

		"Maintain.Conformance",

		"Maintain.LanguageAssociations",

		"Maintain.AssetTables",

		"Maintain.CommandWire",

		"Maintain.ReactorDescriptors",

		"Maintain.TestBuildContract",
	] {
		assert!(
			Manifest.Artifacts.iter().any(|Each| Each.ID == ID),

			"artifact family {ID} is covered"
		);
	}

	assert!(
		Manifest
			.Generators
			.iter()
			.any(|Each| Each.ID == "Maintain.Codegen.DTO"),

		"scanned generator Maintain.Codegen.DTO is covered by the catalog projection"
	);
}

#[test]
fn DigestsAreRealSHA256() {

	let Root = Scratch("digests");

	Write(&Root.join("One.txt"), "hello");

	let (SHA, Bytes) =
		::Generator::Provenance::Digest::File(&Root.join("One.txt"))
			.expect("file digest");

	assert_eq!(
		SHA,

		"2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
	);

	assert_eq!(Bytes, 5);

	Write(&Root.join("Tree/a.txt"), "a");

	Write(&Root.join("Tree/sub/b.txt"), "b");

	let First = ::Generator::Provenance::Digest::Directory(&Root.join("Tree"))
		.expect("tree digest");

	let Second = ::Generator::Provenance::Digest::Directory(&Root.join("Tree"))
		.expect("tree digest");

	assert_eq!(First, Second, "directory digest is deterministic");

	Write(&Root.join("Tree/sub/b.txt"), "changed");

	let Changed =
		::Generator::Provenance::Digest::Directory(&Root.join("Tree"))
			.expect("tree digest");

	assert_ne!(First.0, Changed.0, "a changed leaf changes the tree digest");

	let Glob = ::Generator::Provenance::Digest::Input(&Root, "Tree/*.txt");

	assert_eq!(Glob.Kind, "Glob");

	assert_eq!(Glob.SHA256.len(), 64);

	let Symbolic =
		::Generator::Provenance::Digest::Input(&Root, "Common::Route::Swallow");

	assert_eq!(Symbolic.Kind, "Symbolic");

	assert!(Symbolic.SHA256.is_empty());

	let Missing = ::Generator::Provenance::Digest::Input(
		&Root,

		"Element/Test/Absent.txt",
	);

	assert_eq!(Missing.Kind, "Missing");

	assert!(Missing.SHA256.is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn DriftVerifyWithResolvesStoreSectionCertificateRows() {

	let Root = Scratch("drift-resolver");

	let Store_Path = Root.join("Target/Knowledge.redb");

	std::fs::create_dir_all(Root.join("Target")).expect("target directory");

	Rest::Fact::Upstream::Contribution::Write::Fn(
		&Store_Path,

		&serde_json::json!({
			"APIProposals":[],
			"ConfigurationKeys":[],
			"ContextKeys":[],
			"Extensions":[],
			"Scanned":0,
			"Schema":"Land.VSCodeContributions/1",
			"Skipped":0,
			"SkippedDirectories":[],
			"ViewContainers":[],
			"Views":[],
			"WorkbenchModules":[],
		}),
	)
	.expect("publish contribution fact");

	Store::Contract::Command::Write(
		&Store_Path,

		&[Store::Contract::Command::Type {
			ID: String::from("test.command"),

			Module: String::from("vs/test.ts"),

			Line: Some(1),

			SourceSHA256: None,

			Side: String::from("browser"),

			Derivation: String::from("test"),
		}],
	)
	.expect("seed command table");

	Store::Inventory::Menu::Write(&Store_Path, &[]).expect("seed menu table");

	Store::Inventory::Keybinding::Write(&Store_Path, &[])
		.expect("seed keybinding table");

	Store::Interface::ExtensionPoint::Write(&Store_Path, &[])
		.expect("seed extension-point table");

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain ContributionGraph",

		"contribution-graph/1",

		"Maintain.ContributionGraph",

		"cargo run -q -p Maintain -- ContributionGraph Emit",
	);

	let Key = Hosted::Derivation::Key::Of(&[b"drift-store-section-resolver"]);

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	for Path in [
		"Target/Knowledge.redb#commands",

		"Target/Knowledge.redb#Upstream.Contribution",
	] {
		let Bytes =
			::Generator::Provenance::Digest::Section_Bytes(&Root, Path, None)
				.expect("known section selector")
				.expect("section bytes");

		Certificate.Inputs.push(Hosted::Certificate::DigestRow {
			Path: String::from(Path),

			Kind: String::from("File"),

			SHA256: Hosted::Digest::Bytes::Fn(&Bytes),

			Bytes: 0,

			Policy: String::new(),
		});
	}

	Certificate.Invariants = vec![Hosted::Certificate::Invariant {
		ID: String::from("ok"),

		Ok: true,

		Detail: String::from("ok"),
	}];

	let Relative = "Certificate.json";

	Write(
		&Root.join(Relative),

		&Hosted::Provenance::Emit::JSON(&Certificate)
			.expect("render certificate"),
	);

	let Declaration =
		Hosted::Derivation::Drift::Declaration::New(&Root, &Generator)
			.With_Certificate(Relative)
			.With_Fresh_Certificate(Certificate.clone());

	let Canonical = Hosted::Derivation::Drift::Verify(&Declaration);

	assert!(
		Canonical.Findings.iter().any(|Each| {
			Each.Kind == Hosted::Derivation::Drift::Kind::CertificateProblem
				&& Each.Detail.contains("MissingInput")
		}),

		"canonical verification must report the section row as missing: {:?}",

		Canonical.Findings
	);

	let Resolved = Hosted::Derivation::Drift::Verify_With(
		&Declaration,

		::Generator::Provenance::Digest::Resolve_Certificate_Row(
			&Certificate,

			&Root,
		),
	);

	assert!(
		Resolved.Is_Fresh(),

		"shared resolver must verify store-backed certificate rows: {:?}",

		Resolved.Findings
	);

	// Negative control: when the contribution fact is absent from the store,
	// the shared resolver surfaces the owning store error as UnreadableInput
	// instead of silently classifying the section row as a missing file.
	let Absent = Scratch("drift-resolver-absent");

	let Absent_Store = Absent.join("Target/Knowledge.redb");

	std::fs::create_dir_all(Absent.join("Target")).expect("target directory");

	Store::Contract::Command::Write(
		&Absent_Store,

		&[Store::Contract::Command::Type {
			ID: String::from("test.command"),

			Module: String::from("vs/test.ts"),

			Line: Some(1),

			SourceSHA256: None,

			Side: String::from("browser"),

			Derivation: String::from("test"),
		}],
	)
	.expect("seed command table");

	Store::Inventory::Menu::Write(&Absent_Store, &[]).expect("seed menu table");

	Store::Inventory::Keybinding::Write(&Absent_Store, &[])
		.expect("seed keybinding table");

	Store::Interface::ExtensionPoint::Write(&Absent_Store, &[])
		.expect("seed extension-point table");

	Write(
		&Absent.join(Relative),

		&Hosted::Provenance::Emit::JSON(&Certificate)
			.expect("render certificate"),
	);

	let Absent_Declaration =
		Hosted::Derivation::Drift::Declaration::New(&Absent, &Generator)
			.With_Certificate(Relative)
			.With_Fresh_Certificate(Certificate.clone());

	let Absent_Resolved = Hosted::Derivation::Drift::Verify_With(
		&Absent_Declaration,

		::Generator::Provenance::Digest::Resolve_Certificate_Row(
			&Certificate,

			&Absent,
		),
	);

	assert!(
		Absent_Resolved.Findings.iter().any(|Each| {
			Each.Kind == Hosted::Derivation::Drift::Kind::CertificateProblem
				&& Each.Detail.contains("UnreadableInput")

				&& Each.Detail.contains("contribution fact is absent")
		}),

		"absent contribution facts must surface as an explicit resolver error: {:?}",

		Absent_Resolved.Findings
	);

	let _ = std::fs::remove_dir_all(&Absent);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CheckReportsStaleDriftedMissingAndHeaderFindings() {

	let Root = Scratch("check");

	let mut Ledger = Ledger(&Root);

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	Provenance::Manifest::Write(&Root, &Manifest).expect("write manifest");

	let Fresh =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("fresh check");

	assert!(Fresh.is_empty(), "fresh scratch has no findings: {Fresh:?}");

	Write(&Root.join("Element/Test/Input.txt"), "input-v2\n");

	let Stale =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("stale check");

	assert!(
		Stale.iter().any(|Each| {
			Each.Kind == Provenance::Check::Kind::StaleInput
				&& Each.ID == "Test.Generator"
				&& Each.Regen == "cargo run -q -p Maintain -- Test"
		}),

		"input change is a StaleInput with regen: {Stale:?}"
	);

	Write(&Root.join("Element/Test/Input.txt"), "input-v1\n");

	Write(
		&Root.join("Element/Test/Output.rs"),

		"// Generated by Test Producer (v1.0.0); do not edit.\n\
		 pub const VALUE:&str = \"v2\";\n",
	);

	let Drifted =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("drifted check");

	assert!(
		Drifted.iter().any(|Each| {
			Each.Kind == Provenance::Check::Kind::DriftedOutput
				&& Each.ID == "Test.Generator"
		}),

		"output change is a DriftedOutput: {Drifted:?}"
	);

	std::fs::remove_file(Root.join("Element/Test/Output.rs"))
		.expect("remove output");

	let Missing =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("missing check");

	assert!(
		Missing.iter().any(|Each| {
			Each.Kind == Provenance::Check::Kind::MissingOutput
				&& Each.ID == "Test.Generator"
		}),

		"removed output is a MissingOutput: {Missing:?}"
	);

	Write(
		&Root.join("Element/Test/Output.rs"),

		"// Generated by Another Producer; do not edit.\n",
	);

	let Header =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("header check");

	assert!(
		Header.iter().any(|Each| {
			Each.Kind == Provenance::Check::Kind::HeaderMismatch
				&& Each.ID == "Test.Generator"
		}),

		"wrong banner is a HeaderMismatch: {Header:?}"
	);

	assert!(
		!Provenance::Check::Fn_From(&Root, &Ledger)
			.expect("gate findings")
			.is_empty(),

		"the gate fails while findings remain"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn AnnotatedDeclaredInputMatchesCleanedRecordedPath() {

	let Root = Scratch("annotated-input");

	let mut Ledger = Ledger(&Root);

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	let Entry = Manifest
		.Generators
		.iter()
		.find(|Each| Each.ID == "Test.Generator")
		.expect("generator entry");

	assert_eq!(Entry.Inputs.len(), 1);

	assert_eq!(Entry.Inputs[0].Path, "Element/Test/Input.txt");

	assert_eq!(Entry.Inputs[0].Kind, "File");

	assert_eq!(Entry.Inputs[0].SHA256.len(), 64);

	Provenance::Manifest::Write(&Root, &Manifest).expect("write manifest");

	let Fresh = Provenance::Check::Fn_From(&Root, &Ledger)
		.expect("annotated fresh check");

	assert!(
		Fresh.is_empty(),

		"annotated declared input matches its cleaned recorded path: {Fresh:?}"
	);

	// The annotation is metadata only: drift of the real file is still
	// reported under the canonical path, never hidden by the annotation.
	Write(&Root.join("Element/Test/Input.txt"), "input-v2\n");

	let Stale = Provenance::Check::Fn_From(&Root, &Ledger)
		.expect("annotated stale check");

	assert!(
		Stale.iter().any(|Each| {
			Each.Kind == Provenance::Check::Kind::StaleInput
				&& Each.ID == "Test.Generator"
				&& Each.Path == "Element/Test/Input.txt"
		}),

		"annotated input drift is still a StaleInput: {Stale:?}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn HostedProvenanceParsesVersionedBanners() {

	let Line =
		Hosted::Provenance::Line::Versioned::Fn("Maintain FactKeys", "1.0.0");

	assert_eq!(
		Line,

		"// Generated by Maintain FactKeys (v1.0.0); do not edit."
	);

	let Parsed =
		Hosted::Provenance::Parse::Fn(&Line).expect("versioned banner");

	assert_eq!(Parsed.Producer, "Maintain FactKeys");

	assert_eq!(Parsed.Version.as_deref(), Some("1.0.0"));

	assert!(Hosted::Provenance::Match::Fn(
		&Line,

		"Maintain FactKeys",

		Some("1.0.0")
	));

	assert!(!Hosted::Provenance::Match::Fn(
		&Line,

		"Maintain FactKeys",

		Some("2.0.0")
	));

	assert!(!Hosted::Provenance::Match::Fn(
		&Line,

		"Another Producer",

		Some("1.0.0")
	));

	let Legacy = Hosted::Provenance::Line::Fn("Maintain FactKeys");

	assert!(Hosted::Provenance::Match::Fn(
		&Legacy,

		"Maintain FactKeys",

		Some("1.0.0")
	));

	assert!(Hosted::Provenance::Match::Fn(
		"// Generated by `Maintain FactKeys` from parsed VS Code facts; do not edit.",

		"Maintain FactKeys",

		Some("1.0.0")
	));

	assert!(Hosted::Provenance::Match::Fn(
		"// Generated by Maintain KnowledgeDCE from the static channel route mirror; do not edit.",

		"Maintain KnowledgeDCE",

		Some("5.0.0")
	));

	assert!(!Hosted::Provenance::Match::Fn(
		"// Generated by Maintain Codegen Sync from another source; do not edit.",

		"Maintain Codegen",

		Some("1.0.0")
	));

	let Tagged = "// Generated by Maintain ContributionGraph (Land.ContributionGraph/1); do not edit.";

	assert_eq!(
		Hosted::Provenance::Parse::Fn(Tagged)
			.expect("tagged banner")
			.Version
			.as_deref(),

		Some("Land.ContributionGraph/1")
	);

	assert!(Hosted::Provenance::Match::Fn(
		Tagged,

		"Maintain ContributionGraph",

		Some("Land.ContributionGraph/1")
	));

	let Markdown =
		Hosted::Provenance::Markdown::Versioned::Fn("Maintain Manual", "2.0.0");

	assert_eq!(
		Hosted::Provenance::Parse::Fn(&Markdown)
			.expect("markdown banner")
			.Version
			.as_deref(),

		Some("2.0.0")
	);

	let Hash =
		Hosted::Provenance::Hash::Versioned::Fn("Maintain Template", "1.0.0");

	assert_eq!(Hash, "# Generated by Maintain Template (v1.0.0); do not edit.");

	assert_eq!(
		Hosted::Provenance::Parse::Fn(&Hash)
			.expect("hash banner")
			.Version
			.as_deref(),

		Some("1.0.0")
	);

	assert!(Hosted::Provenance::Match::Fn(
		&Hash,

		"Maintain Template",

		Some("1.0.0")
	));

	assert!(Hosted::Provenance::Match::Fn(
		"# Generated by Maintain Template from .config/land/profiles.toml; do not edit.",

		"Maintain Template",

		Some("1.0.0")
	));
}

#[test]
fn ProvenanceDomainIsCatalogued() {

	let IDs = LibraryMaintain::Derivation::Catalog::IDs();

	assert!(
		IDs.contains(&"Maintain.Provenance"),

		"shared derivation catalog lists Maintain.Provenance: {IDs:?}"
	);
}

fn Rewrite_Ledger(
	Ledger: &mut LibraryMaintain::Registry::Ledger::RegistryLedgerRow,

	Mutate: impl FnOnce(&mut LibraryMaintain::Registry::Ledger::RegistryLedgerRow),
) {

	Mutate(Ledger);
}

#[test]
fn CoverageClassifiesCertificateGateAndDirectiveRows() {

	let Root = Scratch("coverage");

	let mut Ledger = Ledger(&Root);

	let Coverage =
		Provenance::Check::Coverage_From(&Root, &Ledger).expect("coverage");

	assert_eq!(Coverage.Certificate.Value(), 0);

	assert_eq!(Coverage.Gate.Value(), 1);

	assert_eq!(Coverage.Directive.Value(), 0);

	assert!(Coverage.Uncovered.is_empty());

	// A directive-only row emits nothing and needs no certificate or gate.
	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Artifacts = vec![
			LibraryMaintain::Registry::Ledger::Artifact::LedgerArtifactRow {
				ID: String::from("Test.Directive"),

				Domain: String::from("Test"),

				Producer: String::from("Test Producer"),

				Source: String::from("Element/Test/Source.rs"),

				Version: String::from("1.0.0"),

				Schema: String::from("Land.Test/1"),

				Inputs: vec![String::from("Element/Test/Input.txt")],

				Outputs: Vec::new(),

				Regen: String::from("cargo run -q -p Maintain -- Test"),

				Policy: String::from("DirectiveOnly"),

				CertificatePolicy: String::from("DirectiveOnly"),

				..Default::default()
			},
		];
	});

	let Coverage =
		Provenance::Check::Coverage_From(&Root, &Ledger).expect("coverage");

	assert_eq!(Coverage.Directive.Value(), 1);

	assert!(Coverage.Uncovered.is_empty());

	// A row that emits outputs with neither certificate nor gate is uncovered.
	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Artifacts = vec![
			LibraryMaintain::Registry::Ledger::Artifact::LedgerArtifactRow {
				ID: String::from("Test.Uncovered"),

				Domain: String::from("Test"),

				Producer: String::from("Test Producer"),

				Source: String::from("Element/Test/Source.rs"),

				Version: String::from("1.0.0"),

				Schema: String::from("Land.Test/1"),

				Inputs: vec![String::from("Element/Test/Input.txt")],

				Outputs: vec![String::from("Element/Test/Output.rs")],

				Regen: String::from("cargo run -q -p Maintain -- Test"),

				Policy: String::from("CheckedIn"),

				CertificatePolicy: String::new(),

				Gate: String::new(),

				..Default::default()
			},
		];
	});

	let Coverage =
		Provenance::Check::Coverage_From(&Root, &Ledger).expect("coverage");

	assert_eq!(Coverage.Uncovered.len(), 1);

	assert_eq!(Coverage.Uncovered[0].ID, "Test.Uncovered");

	assert_eq!(
		Coverage.Uncovered[0].Kind,

		Provenance::Check::Kind::MissingCoverage
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CertificateCoveredRowCountsAsCertificateCovered() {

	let Root = Scratch("coverage-certificate");

	let mut Ledger = Ledger(&Root);

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Test Producer",

		"1.0.0",

		"Test.Domain",

		"cargo run -q -p Maintain -- Test",
	);

	let Key = Hosted::Derivation::Key::Of(&[b"certificate-coverage"]);

	let Certificate = Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Write(
		&Root.join("Element/Test/Certificate.json"),

		&Hosted::Provenance::Emit::JSON(&Certificate).expect("certificate"),
	);

	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].Certificate =
			String::from("Element/Test/Certificate.json");

		Ledger.Generators[0].CertificatePolicy = String::from("Canonical");

		Ledger.Generators[0].Outputs = vec![
			String::from("Element/Test/Output.rs"),
			String::from("Element/Test/Certificate.json"),
		];
	});

	let Coverage =
		Provenance::Check::Coverage_From(&Root, &Ledger).expect("coverage");

	assert_eq!(Coverage.Certificate.Value(), 1);

	assert_eq!(Coverage.Gate.Value(), 0);

	assert!(Coverage.Uncovered.is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CheckReportsTypedCoverageAndCertificateKinds() {

	let Root = Scratch("typed-findings");

	let mut Ledger = Ledger(&Root);

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	Provenance::Manifest::Write(&Root, &Manifest).expect("write manifest");

	assert!(
		Provenance::Check::Fn_From(&Root, &Ledger)
			.expect("fresh check")
			.is_empty(),

		"fresh scratch has no findings"
	);

	// Outputs with no certificate and no gate: MissingCoverage.
	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].Gate = String::new();
	});

	let Findings =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("coverage check");

	assert!(
		Findings.iter().any(|Each| {
			Each.Kind == Provenance::Check::Kind::MissingCoverage
				&& Each.ID == "Test.Generator"
		}),

		"outputs without certificate or gate are MissingCoverage: {Findings:?}"
	);

	// Restore the gate, declare a certificate that is not an output.
	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].Gate = String::from("TestGate");

		Ledger.Generators[0].CertificatePolicy = String::from("Canonical");

		Ledger.Generators[0].Certificate =
			String::from("Element/Test/Certificate.json");
	});

	let Findings =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("declaration check");

	assert!(
		Findings.iter().any(|Each| {
			Each.Kind == Provenance::Check::Kind::CertificateNotDeclared
				&& Each.ID == "Test.Generator"
		}),

		"a certificate that is not a declared output is CertificateNotDeclared: \
		 {Findings:?}"
	);

	// Write a canonical certificate naming another generator: the ledger row
	// producer mismatch is a typed CertificateGenerator finding.
	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Other Producer",

		"1.0.0",

		"Test.Domain",

		"cargo run -q -p Maintain -- Test",
	);

	Write(
		&Root.join("Element/Test/Certificate.json"),

		&Hosted::Provenance::Emit::JSON(&Hosted::Provenance::Emit::Draft(
			&Generator,

			&Hosted::Derivation::Key::Of(&[b"typed-finding"]),

			&[],
		))
		.expect("certificate"),
	);

	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].Outputs = vec![
			String::from("Element/Test/Output.rs"),
			String::from("Element/Test/Certificate.json"),
		];
	});

	let Findings =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("generator check");

	assert!(
		Findings.iter().any(|Each| {
			Each.Kind == Provenance::Check::Kind::CertificateGenerator
				&& Each.ID == "Test.Generator"
		}),

		"a certificate for another generator is CertificateGenerator: \
		 {Findings:?}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn ProblemCodesMapToTypedFindingKinds() {

	use LibraryMaintain::Provenance::Check::Kind;

	assert_eq!(Kind::From_Problem_Code("StaleInput"), Kind::StaleInput);

	assert_eq!(Kind::From_Problem_Code("DriftedOutput"), Kind::DriftedOutput);

	assert_eq!(Kind::From_Problem_Code("MissingOutput"), Kind::MissingOutput);

	assert_eq!(
		Kind::From_Problem_Code("InvariantFailed"),

		Kind::InvariantFailed
	);

	assert_eq!(Kind::From_Problem_Code("KeyMismatch"), Kind::KeyMismatch);

	assert_eq!(Kind::From_Problem_Code("SomeDomainCode"), Kind::DomainFinding);

	assert_eq!(Kind::StaleInput.As_Str(), "StaleInput");

	assert_eq!(
		serde_json::to_string(&Kind::DriftedOutput).expect("kind json"),

		"\"DriftedOutput\""
	);
}

#[test]
fn LedgerRowsAreCertificateOrGateCovered() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.expect("Element directory")
		.parent()
		.expect("Land root")
		.to_path_buf();

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	let Coverage =
		Provenance::Check::Coverage_From(&Root, &Ledger).expect("coverage");

	assert!(
		Coverage.Uncovered.is_empty(),

		"every generated artifact row is certificate-covered, gate-covered or \
		 directive-only: {:?}",
		Coverage.Uncovered
	);

	assert!(
		Coverage.Certificate.Value()
			+ Coverage.Gate.Value()
			+ Coverage.Directive.Value()
			> 0
	);
}

#[test]
fn CoverageRequiresExplicitCertificatePolicy() {

	let Root = Scratch("coverage-policy");

	let mut Ledger = Ledger(&Root);

	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].CertificatePolicy = String::from("DirectiveOnly");
	});

	let Coverage =
		Provenance::Check::Coverage_From(&Root, &Ledger).expect("coverage");

	assert!(
		Coverage.Uncovered.iter().any(|Each| {
			Each.ID == "Test.Generator"
				&& Each.Kind == Provenance::Check::Kind::InvalidPolicy
		}),

		"a mismatched explicit CertificatePolicy is InvalidPolicy: {:?}",

		Coverage.Uncovered
	);

	let Findings =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("coverage check");

	assert!(
		Findings.iter().any(|Each| {
			Each.ID == "Test.Generator"
				&& Each.Kind == Provenance::Check::Kind::InvalidPolicy
		}),

		"a mismatched explicit CertificatePolicy is InvalidPolicy: {Findings:?}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn GateOnlyCoveragePolicyIsExplicitForDecisionPolicyStateAuthorityAndTestBuild()

{

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.expect("Element directory")
		.parent()
		.expect("Land root")
		.to_path_buf();

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	for ID in [
		"Maintain.DecisionPolicy",

		"Maintain.StateAuthority",

		"Maintain.TestBuildContract",
	] {
		let Row = Ledger
			.Artifacts
			.iter()
			.find(|Each| Each.ID == ID)
			.unwrap_or_else(|| panic!("ledger row {ID}"));

		assert_eq!(
			Row.CertificatePolicy, "GateOnly",

			"{ID} must declare explicit GateOnly CertificatePolicy"
		);

		assert_eq!(Row.Certificate, "", "{ID} has no certificate");

		assert!(!Row.Gate.is_empty(), "{ID} names its gate");
	}
}

/// Prove one store selector resolves to a real table digest and that
/// changing its underlying typed table changes both the input row digest and
/// the declared-inputs stage digest.
fn Assert_Table_Selector_Changes(
	Root: &Path,

	Name: &str,

	Mutate: impl FnOnce(),
) {

	let Selector = format!("Target/Knowledge.redb#{Name}");

	let Before_Row = ::Generator::Provenance::Digest::Input(Root, &Selector);

	assert_eq!(Before_Row.Kind, "File", "{Name} resolves to its typed table");

	assert_eq!(Before_Row.SHA256.len(), 64, "{Name} has a real table digest");

	let Before = ::Generator::Provenance::Digest::Declared_Inputs_Digest(
		Root,

		&[Selector.as_str()],
	);

	Mutate();

	let After_Row = ::Generator::Provenance::Digest::Input(Root, &Selector);

	assert_eq!(After_Row.Kind, "File", "{Name} still resolves after change");

	assert_ne!(
		Before_Row.SHA256, After_Row.SHA256,

		"{Name} table digest changes when its rows change"
	);

	let After = ::Generator::Provenance::Digest::Declared_Inputs_Digest(
		Root,

		&[Selector.as_str()],
	);

	assert_ne!(
		Before, After,

		"Declared_Inputs_Digest changes when the {Name} table changes"
	);
}

#[test]
fn EveryDeclaredStoreSelectorResolvesToARealTableDigest() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.expect("Element directory")
		.parent()
		.expect("Land root")
		.to_path_buf();

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	let mut Declared: Vec<String> = Vec::new();

	for Each in Manifest.Generators.iter().chain(Manifest.Artifacts.iter()) {
		for Row in &Each.Inputs {
			if !Row.Path.starts_with("Target/Knowledge.redb#") {
				continue;
			}

			assert_ne!(
				Row.Kind, "Missing",

				"{} declares unresolved store selector {}",

				Each.ID, Row.Path
			);

			assert_eq!(
				Row.SHA256.len(),

				64,

				"{} {} has a real table digest",

				Each.ID,

				Row.Path
			);

			Declared.push(Row.Path.clone());
		}
	}

	for Expected in [
		"Target/Knowledge.redb#Contract.Service",

		"Target/Knowledge.redb#Contract.Schema",

		"Target/Knowledge.redb#Contract.Channel",

		"Target/Knowledge.redb#Contract.Command",

		"Target/Knowledge.redb#Contract.Proxy",

		"Target/Knowledge.redb#Contract.Selection",

		"Target/Knowledge.redb#Inventory.Surface",

		"Target/Knowledge.redb#Inventory.Menu",

		"Target/Knowledge.redb#Inventory.Keybinding",

		"Target/Knowledge.redb#Lifecycle.Event",

		"Target/Knowledge.redb#Interface.ExtensionPoint",

		"Target/Knowledge.redb#Projection.Consumer",

		"Target/Knowledge.redb#Build.Plan.Editor",

		"Target/Knowledge.redb#Upstream.PromptLocation",

		"Target/Knowledge.redb#Upstream.Constant",

		"Target/Knowledge.redb#Upstream.LifecyclePhase",

		"Target/Knowledge.redb#Upstream.EffectClaim",

		"Target/Knowledge.redb#Upstream.VSCodeSchema",

		"Target/Knowledge.redb#Upstream.VSCodeDTSSurface",

		"Target/Knowledge.redb#Upstream.FactScan",

		"Target/Knowledge.redb#Upstream.FactSnapshot",

		"Target/Knowledge.redb#Upstream.VSCodeAPI",

		"Target/Knowledge.redb#Upstream.VSCodeDTS",
	] {
		assert!(
			Declared.iter().any(|Each| Each.as_str() == Expected),

			"declared ledger selector {Expected} resolves"
		);
	}
}

#[test]
fn StoreSelectorsDigestTheirTypedTableRows() {

	let Root = Scratch("store-selectors");

	let Store_Path = Root.join("Target/Knowledge.redb");

	std::fs::create_dir_all(Root.join("Target")).expect("target directory");

	Store::Contract::Command::Write(
		&Store_Path,

		&[Store::Contract::Command::Type {
			ID: String::from("test.command"),

			Module: String::from("vs/test.ts"),

			Line: Some(1),

			SourceSHA256: None,

			Side: String::from("browser"),

			Derivation: String::from("test"),
		}],
	)
	.expect("seed command table");

	for Name in [
		"Build.Freeze",

		"Build.Lock",

		"Build.Plan",

		"Contract.Capability",

		"Contract.Channel",

		"Contract.Command",

		"Contract.Composition",

		"Contract.Condition",

		"Contract.Proxy",

		"Contract.Route",

		"Contract.Schema",

		"Contract.Selection",

		"Contract.Service",

		"Flow.Connection",

		"Flow.Hook",

		"Flow.Rail",

		"Interface.Boundary",

		"Interface.Extension",

		"Interface.ExtensionPoint",

		"Interface.Host",

		"Interface.Host.Declaration.Entry",

		"Inventory.Keybinding",

		"Inventory.Menu",

		"Inventory.Surface",

		"Knowledge.Concept",

		"Knowledge.Mined",

		"Lifecycle.Event",

		"Lifecycle.StateFamily",

		"Lifecycle.Terminal",

		"Projection.Column",

		"Projection.Consumer",

		"Projection.Filter",

		"Projection.Index",

		"Projection.Listener",

		"Projection.Requirement",

		"Projection.Subscription",

		"Projection.View",

		"Upstream.Constant",

		"Upstream.EffectClaim",

		"Upstream.FactScan",

		"Upstream.FactSnapshot",

		"Upstream.LifecyclePhase",

		"Upstream.PromptLocation",

		"Upstream.VSCodeAPI",

		"Upstream.VSCodeDTS",

		"Upstream.VSCodeDTSSurface",
	] {
		let Selector = format!("Target/Knowledge.redb#{Name}");

		let Row = ::Generator::Provenance::Digest::Input(&Root, &Selector);

		assert_eq!(Row.Kind, "File", "{Name} resolves to its typed table");

		assert_eq!(Row.SHA256.len(), 64, "{Name} has a real table digest");
	}

	Assert_Table_Selector_Changes(&Root, "Contract.Command", || {
		Store::Contract::Command::Write(
			&Store_Path,

			&[Store::Contract::Command::Type {
				ID: String::from("test.command.changed"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),

				SourceSHA256: None,

				Side: String::from("browser"),

				Derivation: String::from("test"),
			}],
		)
		.expect("change command table");
	});

	Assert_Table_Selector_Changes(&Root, "Contract.Service", || {
		Store::Contract::Service::Write(
			&Store_Path,

			&[Store::Contract::Service::Type {
				ID: String::from("testService"),

				Symbol: String::from("ITestService"),

				Type: String::from("ITestService"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),

				SourceSHA256: None,

				Side: String::from("browser"),

				Dependents: 1,

				Resolution: Store::Contract::Service::Resolution {
					Mechanism: String::from("createDecorator"),

					Module: String::from("vs/test.ts"),

					Key: String::from("ID"),

					Evidence: String::from("test"),
				},

				Derivation: String::from("test"),
			}],
		)
		.expect("change service table");
	});

	Assert_Table_Selector_Changes(&Root, "Contract.Schema", || {
		Store::Contract::Schema::Write(
			&Store_Path,

			&[Store::Contract::Schema::Type {
				ID: String::from("vs/test.ts#ITest"),

				Kind: String::from("interface"),

				Name: String::from("ITest"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),

				SourceSHA256: None,

				Side: String::from("browser"),

				Extends: Vec::new(),

				Members: Vec::new(),

				Holes: Vec::new(),

				Derivation: String::from("test"),
			}],
		)
		.expect("change schema table");
	});

	Assert_Table_Selector_Changes(&Root, "Contract.Channel", || {
		Store::Contract::Channel::Write(
			&Store_Path,

			&[Store::Contract::Channel::Type {
				ID: String::from("testChannel"),

				Target: String::from("handler"),

				Service: String::from("testService"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),

				SourceSHA256: None,

				Side: String::from("browser"),

				Derivation: String::from("test"),
			}],
		)
		.expect("change channel table");
	});

	Assert_Table_Selector_Changes(&Root, "Contract.Proxy", || {
		Store::Contract::Proxy::Write(
			&Store_Path,

			&[Store::Contract::Proxy::Type {
				ID: String::from("MainThreadTest"),

				Interface: String::from("MainThreadTestShape"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),

				SourceSHA256: None,

				Side: String::from("browser"),

				Derivation: String::from("test"),
			}],
		)
		.expect("change proxy table");
	});

	Assert_Table_Selector_Changes(&Root, "Contract.Route", || {
		Store::Contract::Route::Write(
			&Store_Path,

			&[Store::Contract::Route::Type {
				Command: String::from("test.command"),

				Handler: String::from("TestHandler"),

				Owner: String::from("Mountain"),

				Capability: String::new(),

				State: String::from("Routed"),
			}],
		)
		.expect("change route table");
	});

	Assert_Table_Selector_Changes(&Root, "Contract.Selection", || {
		Store::Contract::Selection::Write(
			&Store_Path,

			&[Store::Contract::Selection::Type {
				ID: String::from("Active"),

				Composition: String::from("Full"),

				Host: String::from("Mountain"),
			}],
		)
		.expect("change selection table");
	});

	Assert_Table_Selector_Changes(&Root, "Inventory.Menu", || {
		Store::Inventory::Menu::Write(
			&Store_Path,

			&[Store::Inventory::Menu::Type {
				Command: String::from("test.command"),

				Group: String::from("navigation"),

				When: String::new(),

				Module: String::from("vs/test.ts"),

				Line: Some(1),
			}],
		)
		.expect("change menu table");
	});

	Assert_Table_Selector_Changes(&Root, "Inventory.Keybinding", || {
		Store::Inventory::Keybinding::Write(
			&Store_Path,

			&[Store::Inventory::Keybinding::Type {
				Command: String::from("test.command"),

				Key: String::from("ctrl+k"),

				When: String::new(),

				Platform: String::from("win"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),
			}],
		)
		.expect("change keybinding table");
	});

	Assert_Table_Selector_Changes(&Root, "Inventory.Surface", || {
		Store::Inventory::Surface::Write(
			&Store_Path,

			&[Store::Inventory::Surface::Type {
				ID: String::from(
					"RendererMain/channel-registration/testChannel",
				),

				Plane: String::from("RendererMain"),

				Mechanism: String::from("channel-registration"),

				Key: String::from("testChannel"),

				Method: String::new(),

				Signature: String::new(),

				Owner: String::from("Common"),

				Provider: String::from("Native"),

				Source: String::from("vs/test.ts:1"),

				Status: String::from("Derived"),

				Derivation: String::from("test"),
			}],
		)
		.expect("change surface table");
	});

	Assert_Table_Selector_Changes(&Root, "Lifecycle.Event", || {
		Store::Lifecycle::Event::Write(
			&Store_Path,

			&[Store::Lifecycle::Event::Type {
				Service: String::from("ITestService"),

				Name: String::from("onDidTest"),

				Signature: String::from("(e: TestEvent) => void"),

				Module: String::from("vs/test.ts"),

				Line: 1,
			}],
		)
		.expect("change event table");
	});

	Assert_Table_Selector_Changes(&Root, "Interface.ExtensionPoint", || {
		Store::Interface::ExtensionPoint::Write(
			&Store_Path,

			&[Store::Interface::ExtensionPoint::Type {
				ID: String::from("test.point"),

				Owner: String::from("Common"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),
			}],
		)
		.expect("change extension point table");
	});

	Assert_Table_Selector_Changes(&Root, "Projection.Consumer", || {
		Store::Projection::Consumer::Write(
			&Store_Path,

			&[Store::Projection::Consumer::Type {
				Service: String::from("testService@vs/test.ts"),

				Symbol: String::from("ITestService"),

				Module: String::from("vs/consumer.ts"),

				Context: String::from("browser"),
			}],
		)
		.expect("change consumer table");
	});

	Assert_Table_Selector_Changes(&Root, "Build.Plan.Editor", || {
		Store::Build::Plan::Write(
			&Store_Path,

			&[Store::Build::Plan::Type {
				ID: String::from("Editor"),

				Schema: String::from("Land.BehaviouralIR/0"),

				Revision: String::from("test"),

				Text: String::from("{}"),

				Digest: String::from("0"),

				Derivation: String::from("test"),
			}],
		)
		.expect("change editor plan row");
	});

	let Editor_Before = ::Generator::Provenance::Digest::Input(
		&Root,

		"Target/Knowledge.redb#Build.Plan.Editor",
	)
	.SHA256;

	Store::Build::Plan::Write(
		&Store_Path,

		&[
			Store::Build::Plan::Type {
				ID: String::from("Editor"),

				Schema: String::from("Land.BehaviouralIR/0"),

				Revision: String::from("test"),

				Text: String::from("{}"),

				Digest: String::from("0"),

				Derivation: String::from("test"),
			},

			Store::Build::Plan::Type {
				ID: String::from("Other"),

				Schema: String::from("Land.BehaviouralIR/0"),

				Revision: String::from("test"),

				Text: String::from("{}"),

				Digest: String::from("0"),

				Derivation: String::from("test"),
			},
		],
	)
	.expect("write another plan row");

	assert_eq!(
		Editor_Before,

		::Generator::Provenance::Digest::Input(
			&Root,

			"Target/Knowledge.redb#Build.Plan.Editor"
		)
		.SHA256,

		"another plan row leaves Build.Plan.Editor unchanged"
	);

	Assert_Table_Selector_Changes(&Root, "Upstream.Constant", || {
		Store::Upstream::Constant::Write(
			&Store_Path,

			&[Store::Upstream::Constant::Type {
				Name: String::from("TEST_CONSTANT"),

				Value: String::from("1"),

				Family: String::from("test.ts"),

				Origin: String::from("vs/test.ts:1"),
			}],
		)
		.expect("change constant table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.EffectClaim", || {
		Store::Upstream::EffectClaim::Write(
			&Store_Path,

			&[Store::Upstream::EffectClaim::Type {
				Domain: String::from("test"),

				Method: String::from("run"),

				Kind: String::from("Exact"),

				Known: true,
			}],
		)
		.expect("change effect claim table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.FactScan", || {
		Store::Upstream::FactScan::Write(
			&Store_Path,

			&[Store::Upstream::FactScan::Type {
				Key: String::from("Rest.Fact"),

				Matched: Vec::new(),

				Scanned: 1,

				Skipped: 0,
			}],
		)
		.expect("change fact scan table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.FactSnapshot", || {
		Store::Upstream::FactSnapshot::Write(
			&Store_Path,

			&[Store::Upstream::FactSnapshot::Type {
				Key: String::from("Rest.Fact"),

				Schema: String::from("land.fact-snapshot/1"),

				Generator: String::from("Rest Fact"),

				Version: String::from("1"),

				UpstreamRoot: String::from(
					"Dependency/Microsoft/Dependency/Editor",
				),

				UpstreamVersion: String::new(),

				UpstreamCommit: String::from("test"),

				UpstreamDigest: String::new(),

				Scanned: 1,

				Skipped: 0,

				Tables: BBTreeMap::new(),

				Inputs: BBTreeMap::new(),
			}],
		)
		.expect("change fact snapshot table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.LifecyclePhase", || {
		Store::Upstream::LifecyclePhase::Write(
			&Store_Path,

			&[Store::Upstream::LifecyclePhase::Type {
				Name: String::from("Starting"),

				Value: 1,

				Origin: String::from("vs/lifecycle.ts:1"),
			}],
		)
		.expect("change lifecycle phase table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.PromptLocation", || {
		Store::Upstream::PromptLocation::Write(
			&Store_Path,

			&[Store::Upstream::PromptLocation::Type {
				Family: String::from("Folder"),

				Name: String::from("Folder"),

				Path: String::from("~/prompts"),

				Source: String::new(),

				Storage: String::new(),

				Origin: String::from("vs/test.ts:1"),
			}],
		)
		.expect("change prompt location table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.VSCodeAPI", || {
		Store::Upstream::VSCodeAPI::Write(
			&Store_Path,

			&[Store::Upstream::VSCodeAPI::Type {
				ID: String::from("RendererExtHost/vscode-api/test"),

				Plane: String::from("RendererExtHost"),

				Mechanism: String::from("vscode-api"),

				Key: String::from("test.run"),

				Method: String::from("run"),

				Signature: String::from("() => void"),

				Owner: String::from("Common"),

				Provider: String::from("Native"),

				Source: String::from("vs/test.d.ts:1"),

				Status: String::from("Derived"),

				Derivation: String::from("test"),
			}],
		)
		.expect("change vscode API table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.VSCodeDTS", || {
		Store::Upstream::VSCodeDTS::Write(
			&Store_Path,

			&[Store::Upstream::VSCodeDTS::Type {
				Key: String::from("vscode-dts"),

				Namespaces: 1,

				Declarations: 1,

				Members: 1,
			}],
		)
		.expect("change vscode dts table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.VSCodeDTSSurface", || {
		Store::Upstream::VSCodeDTSSurface::Write(
			&Store_Path,

			&[Store::Upstream::VSCodeDTSSurface::Type {
				Index: 0,

				Namespace: String::from("vscode"),

				Name: String::from("test"),

				Kind: String::from("function"),

				Documentation: String::new(),
			}],
		)
		.expect("change vscode dts surface table");
	});

	Store::Upstream::VSCodeSchemaMeta::Write(
		&Store_Path,

		&[Store::Upstream::VSCodeSchemaMeta::Type {
			Key: String::from("schema"),

			Interfaces: 0,

			Methods: 0,

			API: 0,

			Types: 0,
		}],
	)
	.expect("seed vscode schema meta row");

	Assert_Table_Selector_Changes(&Root, "Upstream.VSCodeSchema", || {
		Store::Upstream::VSCodeSchemaAPI::Write(
			&Store_Path,

			&[Store::Upstream::VSCodeSchemaAPI::Type {
				Index: 0,

				Namespace: String::from("vscode"),

				Name: String::from("test"),

				Params: Vec::new(),

				Returns: String::from("void"),
			}],
		)
		.expect("change vscode schema API table");
	});

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn ParallelManifestAndCheckMatchSequentialPasses() {

	// Negative control for the parallel entry hashing and per-row finding
	// checks: concurrent manifest builds and provenance checks over one scratch
	// tree must produce the exact same manifest bytes and finding rows as a
	// sequential pass, including non-empty stale-input findings.
	let Root = Scratch("parallel-determinism");

	let Ledger = Ledger(&Root);

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	Provenance::Manifest::Write(&Root, &Manifest).expect("write manifest");

	Write(&Root.join("Element/Test/Input.txt"), "input-v2\n");

	let Sequential_Text = Provenance::Manifest::JSON(
		&Provenance::Manifest::Build_From(&Root, &Ledger)
			.expect("sequential manifest"),
	)
	.expect("manifest text");

	let Sequential_Findings =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("sequential check");

	assert!(
		Sequential_Findings
			.iter()
			.any(|Each| Each.Kind == Provenance::Check::Kind::StaleInput),

		"the scratch tree produces stale-input findings"
	);

	let Concurrent: Vec<(String, Vec<Provenance::Check::Finding>)> =
		std::thread::scope(|Scope| {
			let Handles: Vec<_> = (0..4)
				.map(|_| {
					Scope.spawn(|| {
						let Manifest =
							Provenance::Manifest::Build_From(&Root, &Ledger)
								.expect("concurrent manifest");

						let Text = Provenance::Manifest::JSON(&Manifest)
							.expect("concurrent manifest text");

						let Findings =
							Provenance::Check::Fn_From(&Root, &Ledger)
								.expect("concurrent check");

						(Text, Findings)
					})
				})
				.collect();

			Handles
				.into_iter()
				.map(|Handle| Handle.join().expect("parallel worker"))
				.collect()
		});

	for (Text, Findings) in Concurrent {
		assert_eq!(
			Text, Sequential_Text,

			"concurrent manifest bytes equal the sequential pass"
		);

		assert_eq!(
			Findings, Sequential_Findings,

			"concurrent findings equal the sequential pass"
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

// ---------------------------------------------------------------------------
// Shard-aware Merkle roots and per-shard verification
// ---------------------------------------------------------------------------

fn Seed_Shard_Store(Root: &Path) -> PathBuf {

	let Store_Path = Root.join("Target/Knowledge.redb");

	std::fs::create_dir_all(Root.join("Target")).expect("target directory");

	Store::Contract::Command::Write(
		&Store_Path,

		&[Store::Contract::Command::Type {
			ID: String::from("test.command"),

			Module: String::from("vs/test.ts"),

			Line: Some(1),

			SourceSHA256: None,

			Side: String::from("browser"),

			Derivation: String::from("test"),
		}],
	)
	.expect("seed command table");

	Store::Upstream::Constant::Write(
		&Store_Path,

		&[Store::Upstream::Constant::Type {
			Name: String::from("test.constant"),

			Value: String::from("value"),

			Family: String::from("family"),

			Origin: String::from("origin:1"),
		}],
	)
	.expect("seed upstream constant table");

	Store::Shard::Seal::All::Fn(&Store_Path).expect("seal every shard");

	Store_Path
}

fn Shard_Certificate(
	Inputs: Vec<Hosted::Certificate::DigestRow>,

	Outputs: Vec<Hosted::Certificate::DigestRow>,
) -> Hosted::Derivation::Certificate {

	Hosted::Derivation::Certificate {
		Schema: Hosted::Certificate::Schema.to_string(),

		Machine: Hosted::Derivation::MachineVersion.to_string(),

		Domain: String::from("Maintain.Test"),

		Generator: String::from("Maintain Test"),

		Version: String::from("test/1"),

		Input: Hosted::Derivation::Key(String::new()),

		Key: Hosted::Derivation::Key(String::new()),

		Dependencies: Vec::new(),

		Stages: Vec::new(),

		Inputs,

		Outputs,

		Findings: Vec::new(),

		Invariants: Vec::new(),

		Regen: String::from("Maintain Test"),

		Policy: String::from("CheckedIn"),

		Metadata: Default::default(),
	}
}

fn Command_Row(ID: &str, Line: u32) -> Store::Contract::Command::Type {

	Store::Contract::Command::Type {
		ID: ID.to_string(),

		Module: String::from("vs/test.ts"),

		Line: Some(Line),

		SourceSHA256: None,

		Side: String::from("browser"),

		Derivation: String::from("test"),
	}
}

#[test]
fn ShardMerkleRootsAndVerificationReuseUnchangedShardOutcomes() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("shard-merkle");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",

		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	let Store_Path = Seed_Shard_Store(&Root);

	let Names: Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| Each.Name().to_string())
		.collect();

	let Roots = Provenance::Shard::Roots(&Root).expect("shard roots");

	assert_eq!(
		Roots.iter().map(|(Name, _)| Name.clone()).collect::<Vec<_>>(),

		Names,

		"roots follow Store::Shard::All order"
	);

	assert_eq!(
		Roots,

		Provenance::Shard::Roots(&Root).expect("repeated shard roots"),

		"per-shard Merkle roots are deterministic"
	);

	let Root_All =
		Provenance::Shard::Root_All(&Root).expect("store shard root");

	assert_eq!(
		Root_All,

		Provenance::Shard::Root_All(&Root).expect("repeated store shard root")
	);

	let Contract_Root = Roots
		.iter()
		.find(|(Name, _)| Name == "Contract")
		.expect("contract root")
		.1
		.clone();

	let Upstream_Root = Roots
		.iter()
		.find(|(Name, _)| Name == "Upstream")
		.expect("upstream root")
		.1
		.clone();

	assert_ne!(Contract_Root, Upstream_Root);

	let Full = Store::Shard::Verify::Fn(&Store_Path).expect("full verify");

	assert!(Full.is_empty(), "{Full:?}");

	assert_eq!(
		Provenance::Shard::All_Problems(&Root, false)
			.expect("uncached shard verify"),

		Full,

		"uncached per-shard verification equals full-store Verify"
	);

	let First =
		Provenance::Shard::Verify(&Root, true).expect("first cached verify");

	assert_eq!(First.len(), Names.len());

	assert!(
		First.iter().all(|Each| Each.Passed && Each.Problems.is_empty()),

		"{First:?}"
	);

	assert!(
		First.iter().all(|Each| Each.Cache != Hosted::Stage::Cache_Status::Hit),

		"first pass computes every shard body"
	);

	let Second =
		Provenance::Shard::Verify(&Root, true).expect("second cached verify");

	for Each in &Second {
		let Before = First
			.iter()
			.find(|One| One.Shard == Each.Shard)
			.expect("matching first result");

		assert_eq!(Each.Root, Before.Root);

		assert_eq!(Each.Digest, Before.Digest);

		assert!(Each.Passed, "{}", Each.Shard);

		assert_eq!(
			Each.Cache,

			Hosted::Stage::Cache_Status::Hit,

			"{} must reuse its verified pass",

			Each.Shard
		);

		assert!(!Each.Recorded);
	}

	let Outcomes = LibraryMaintain::Validate::Incremental::Outcomes(&Root);

	let Shard_Rows: Vec<_> = Outcomes
		.iter()
		.filter(|Each| Each.Stage == Provenance::Shard::Stage)
		.collect();

	assert_eq!(Shard_Rows.len(), Names.len(), "{Shard_Rows:?}");

	for Name in &Names {
		assert!(
			Shard_Rows.iter().any(|Each| &Each.Name == Name && Each.Passed),

			"shared Outcomes ledger lists shard {Name}"
		);
	}

	let Report = Provenance::Report::JSON_With(&[], 0, false, &Second);

	assert_eq!(
		Report["shards"].as_array().map(Vec::len),

		Some(Names.len()),

		"JSON_With surfaces per-shard results"
	);

	assert!(Provenance::Report::JSON(&[], 0, false).get("shards").is_none());

	// Mutate one shard without resealing: only that shard recomputes and fails;
	// every other shard replays its verified pass.
	Store::Contract::Command::Write(
		&Store_Path,

		&[Command_Row("test.command", 1), Command_Row("test.command.two", 2)],
	)
	.expect("mutate contract shard");

	let Changed =
		Provenance::Shard::Verify(&Root, true).expect("changed shard verify");

	let Contract = Changed
		.iter()
		.find(|Each| Each.Shard == "Contract")
		.expect("contract result");

	assert!(!Contract.Passed);

	assert!(!Contract.Problems.is_empty());

	assert_eq!(Contract.Cache, Hosted::Stage::Cache_Status::Miss);

	for Each in &Changed {
		if Each.Shard == "Contract" {
			continue;
		}

		assert!(Each.Passed, "{}", Each.Shard);

		assert_eq!(
			Each.Cache,

			Hosted::Stage::Cache_Status::Hit,

			"{} must not recompute for another shard's change",

			Each.Shard
		);
	}

	let Full_After = Store::Shard::Verify::Fn(&Store_Path)
		.expect("full verify after mutation");

	assert!(!Full_After.is_empty());

	assert_eq!(
		Provenance::Shard::All_Problems(&Root, true).expect("cached problems"),

		Full_After,

		"cached per-shard problems equal full-store Verify"
	);

	// Reseal: the prior failure was never recorded, so the changed shard
	// recomputes, passes, and only then becomes reusable.
	assert!(
		Store::Shard::Seal::Fn(
			&Store_Path,

			Store::Shard::Enum::StoreShardEnum::Contract
		)
		.expect("reseal contract")
	);

	let Resealed =
		Provenance::Shard::Verify(&Root, true).expect("resealed verify");

	let Contract = Resealed
		.iter()
		.find(|Each| Each.Shard == "Contract")
		.expect("resealed contract result");

	assert!(Contract.Passed);

	assert_eq!(Contract.Cache, Hosted::Stage::Cache_Status::Miss);

	assert!(Resealed.iter().all(|Each| Each.Passed));

	assert!(
		Provenance::Shard::All_Problems(&Root, true)
			.expect("cached problems after reseal")
			.is_empty()
	);

	let Again =
		Provenance::Shard::Verify(&Root, true).expect("reused resealed verify");

	assert_eq!(
		Again
			.iter()
			.find(|Each| Each.Shard == "Contract")
			.expect("reused contract result")
			.Cache,

		Hosted::Stage::Cache_Status::Hit
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CertificateShardDigestTracksOnlyReferencedShardRoots() {

	let Root = Scratch("certificate-shard");

	let Store_Path = Seed_Shard_Store(&Root);

	let Roots = Provenance::Shard::Roots(&Root).expect("shard roots");

	let Row = |Path: &str| {
		Hosted::Certificate::DigestRow {
			Path: Path.to_string(),

			Kind: String::from("Section"),

			SHA256: String::from("x"),

			Bytes: 1,

			Policy: String::from("CheckedIn"),
		}
	};

	let Contract = Shard_Certificate(
		vec![Row("Target/Knowledge.redb#Contract.Command")],

		Vec::new(),
	);

	let Upstream = Shard_Certificate(
		vec![Row("Target/Knowledge.redb#Upstream.Constant")],

		Vec::new(),
	);

	let Plain =
		Shard_Certificate(vec![Row("Element/Test/Input.txt")], Vec::new());

	let Contract_Digest =
		Provenance::Shard::Certificate_Shard_Digest(&Roots, &Contract);

	let Upstream_Digest =
		Provenance::Shard::Certificate_Shard_Digest(&Roots, &Upstream);

	assert!(!Contract_Digest.is_empty());

	assert_ne!(Contract_Digest, Upstream_Digest);

	assert!(
		Provenance::Shard::Certificate_Shard_Digest(&Roots, &Plain).is_empty()
	);

	assert_eq!(
		Provenance::Shard::Section_Shards(
			"Target/Knowledge.redb#Contract.Command"
		),

		vec!["Contract"]
	);

	assert_eq!(
		Provenance::Shard::Section_Shards(
			"Target/Knowledge.redb#DerivedDecisionPolicy"
		),

		vec!["Derived"]
	);

	assert!(
		Provenance::Shard::Section_Shards("Element/Test/Input.txt").is_empty()
	);

	// Changing the Contract shard changes only the digest of certificates that
	// reference that shard; a certificate on another shard keeps its digest.
	Store::Contract::Command::Write(
		&Store_Path,

		&[Command_Row("test.command", 1), Command_Row("test.command.two", 2)],
	)
	.expect("mutate contract shard");

	let Changed_Roots =
		Provenance::Shard::Roots(&Root).expect("changed shard roots");

	assert_ne!(
		Provenance::Shard::Certificate_Shard_Digest(&Changed_Roots, &Contract),

		Contract_Digest
	);

	assert_eq!(
		Provenance::Shard::Certificate_Shard_Digest(&Changed_Roots, &Upstream),

		Upstream_Digest
	);

	let _ = std::fs::remove_dir_all(&Root);
}

fn Constant_Row(Name: &str) -> Store::Upstream::Constant::Type {

	Store::Upstream::Constant::Type {
		Name: Name.to_string(),

		Value: String::from("value"),

		Family: String::from("family"),

		Origin: String::from("origin:1"),
	}
}

fn Service_Row(ID: &str) -> Store::Contract::Service::Type {

	Store::Contract::Service::Type {
		Dependents: 0,

		Derivation: String::from("test"),

		ID: ID.to_string(),

		Line: Some(1),

		Module: String::from("vs/test.ts"),

		Resolution: Store::Contract::Service::Resolution {
			Evidence: String::from("createDecorator('testService')"),

			Key: String::from("ID"),

			Mechanism: String::from("createDecorator"),

			Module: String::from("vs/test.ts"),
		},

		Side: String::from("browser"),

		SourceSHA256: None,

		Symbol: String::from("ITestService"),

		Type: String::new(),
	}
}

fn Verified_Certificate(
	Inputs: Vec<Hosted::Certificate::DigestRow>,
) -> Hosted::Derivation::Certificate {

	let Input_Key =
		Hosted::Derivation::Key::Of(&[b"certificate-test".as_slice()]);

	let Key = Hosted::Derivation::Machine::Fold_Key(&Input_Key, &[]);

	Hosted::Derivation::Certificate {
		Schema: Hosted::Certificate::Schema.to_string(),

		Machine: Hosted::Derivation::MachineVersion.to_string(),

		Domain: String::from("Maintain.Test"),

		Generator: String::from("Maintain Test"),

		Version: String::from("test/1"),

		Input: Input_Key,

		Key,

		Dependencies: Vec::new(),

		Stages: Vec::new(),

		Inputs,

		Outputs: Vec::new(),

		Findings: Vec::new(),

		Invariants: Vec::new(),

		Regen: String::from("Maintain Test"),

		Policy: String::from("CheckedIn"),

		Metadata: Default::default(),
	}
}

fn Certificate_Outcomes(
	Root: &Path,
) -> Vec<LibraryMaintain::Validate::Incremental::Outcome_Row> {

	LibraryMaintain::Validate::Incremental::Outcomes(Root)
		.into_iter()
		.filter(|Each| {
			Each.Stage == LibraryMaintain::Validate::Certificate::Stage
				&& Each.Name == "Cert.json"
		})
		.collect()
}

#[test]
fn CertificateOutcomeCacheFoldsPerShardMerkleRoots() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("certificate-shard-cache");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",

		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	LibraryMaintain::Performance::Metrics::Certificate::Clear();

	let Store_Path = Seed_Shard_Store(&Root);

	let Selector = "Target/Knowledge.redb#Contract.Command";

	let Section = ::Generator::Provenance::Digest::Input(&Root, Selector);

	assert_eq!(Section.Kind, "File", "section selector resolves");

	let Row = Hosted::Certificate::DigestRow {
		Path: Selector.to_string(),

		Kind: String::from("Section"),

		SHA256: Section.SHA256.clone(),

		Bytes: Section.Bytes,

		Policy: String::from("CheckedIn"),
	};

	let Fresh = Verified_Certificate(vec![Row]);

	let Text = Hosted::Certificate::JSON(&Fresh).expect("render certificate");

	std::fs::write(Root.join("Cert.json"), &Text).expect("write certificate");

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain Test",

		"test/1",

		"Maintain.Test",

		"Maintain Test",
	);

	let Check = || {
		let Resolve = ::Generator::Provenance::Digest::Resolve_Certificate_Row(
			&Fresh, &Root,
		);

		LibraryMaintain::Validate::Certificate::Verify_Certificate_With(
			&Root,

			"Cert.json",

			&Fresh,

			&Generator,

			Resolve,
		)
	};

	let First = Check();

	assert!(First.is_empty(), "{First:?}");

	let Before = Certificate_Outcomes(&Root);

	assert_eq!(Before.len(), 1, "the passing certificate outcome is recorded");

	assert!(Before[0].Passed);

	let Original_Input = Before[0].Input_Digest.clone();

	let Original_Output = Before[0].Output_Digest.clone();

	// Repeating the exact verification replays the cached pass.
	assert!(Check().is_empty());

	let Repeated = Certificate_Outcomes(&Root);

	assert_eq!(Repeated.len(), 1);

	assert_eq!(Repeated[0].Input_Digest, Original_Input);

	assert_eq!(Repeated[0].Output_Digest, Original_Output);

	// A change in another shard leaves the Contract shard root and the
	// certificate's referenced section unchanged: the cached pass is reused.
	Store::Upstream::Constant::Write(
		&Store_Path,

		&[Constant_Row("test.constant"), Constant_Row("test.constant.two")],
	)
	.expect("change upstream shard");

	assert!(
		Check().is_empty(),

		"other-shard change keeps the certificate pass"
	);

	let Other = Certificate_Outcomes(&Root);

	assert_eq!(Other.len(), 1);

	assert_eq!(
		Other[0].Input_Digest, Original_Input,

		"another shard's change must not invalidate the certificate outcome"
	);

	// A sibling table in the same Contract shard changes the Contract Merkle
	// root while Contract.Command's own section digest is unchanged: the
	// shard-aware key misses and the certificate recomputes and passes.
	Store::Contract::Service::Write(
		&Store_Path,

		&[Service_Row("test.service")],
	)
	.expect("change sibling contract table");

	assert!(Check().is_empty(), "sibling table change still verifies");

	let Shard_Changed = Certificate_Outcomes(&Root);

	assert_eq!(Shard_Changed.len(), 1);

	assert_ne!(
		Shard_Changed[0].Input_Digest, Original_Input,

		"a changed per-shard Merkle root must change the certificate outcome key"
	);

	let Shard_Input = Shard_Changed[0].Input_Digest.clone();

	// The referenced section itself changes: verification fails and the failed
	// outcome is never recorded, so the recorded pass stays the prior key.
	Store::Contract::Command::Write(
		&Store_Path,

		&[Command_Row("test.command", 1), Command_Row("test.command.two", 2)],
	)
	.expect("change referenced section");

	let Stale = Check();

	assert!(
		!Stale.is_empty(),

		"a stale referenced section must fail certificate verification"
	);

	let Failed = Certificate_Outcomes(&Root);

	assert_eq!(Failed.len(), 1);

	assert_eq!(
		Failed[0].Input_Digest, Shard_Input,

		"a failed verification must not overwrite the recorded pass"
	);

	// Restoring the referenced section restores the prior identity and replays
	// the cached pass without recomputing.
	Store::Contract::Command::Write(
		&Store_Path,

		&[Command_Row("test.command", 1)],
	)
	.expect("restore referenced section");

	assert!(Check().is_empty(), "restored section replays the cached pass");

	let Restored = Certificate_Outcomes(&Root);

	assert_eq!(Restored.len(), 1);

	assert_eq!(Restored[0].Input_Digest, Shard_Input);

	// The root-computing helper agrees with the precomputed-roots helper, and a
	// certificate without store sections has no shard digest.
	let Roots = Provenance::Shard::Roots(&Root).expect("shard roots");

	assert_eq!(
		Provenance::Shard::Certificate_Shard_Digest_For(&Root, &Fresh),

		Provenance::Shard::Certificate_Shard_Digest(&Roots, &Fresh)
	);

	let Plain = Shard_Certificate(
		vec![Hosted::Certificate::DigestRow {
			Path: String::from("Element/Test/Input.txt"),

			Kind: String::from("File"),

			SHA256: String::from("x"),

			Bytes: 1,

			Policy: String::from("CheckedIn"),
		}],

		Vec::new(),
	);

	assert!(
		Provenance::Shard::Certificate_Shard_Digest_For(&Root, &Plain)
			.is_empty()
	);

	// Full-store Verify equivalence is preserved after the direct writes.
	assert_eq!(
		Provenance::Shard::All_Problems(&Root, false).expect("shard problems"),

		Store::Shard::Verify::Fn(&Store_Path).expect("full verify")
	);

	let Collector =
		LibraryMaintain::Performance::Metrics::Certificate::Snapshot()
			.expect("certificate outcome cache collector");

	assert_eq!(Collector.Hits, 3);

	assert_eq!(Collector.Misses, 3);

	assert_eq!(Collector.Rechecks, 0);

	assert_eq!(Collector.Recorded, 2);

	let Certificate_Row = Collector
		.Certificates
		.iter()
		.find(|Each| Each.Name == "Cert.json")
		.expect("certificate collector row");

	assert_eq!(
		(
			Certificate_Row.Hits,

			Certificate_Row.Misses,

			Certificate_Row.Rechecks,

			Certificate_Row.Recorded
		),

		(3, 3, 0, 2)
	);

	let Root_All =
		Provenance::Shard::Root_All(&Root).expect("store shard root");

	let Metrics_Sample = LibraryMaintain::Performance::Metrics::Sample {
		Certificate: Some(Collector.clone()),

		Outcomes: LibraryMaintain::Validate::Incremental::Outcomes(&Root),

		Shard_Roots: Roots.clone(),

		Shard_Root_All: Root_All.clone(),

		..Default::default()
	};

	let Report = LibraryMaintain::Performance::Metrics::Build(&Metrics_Sample);

	let Verification =
		Report.Verification.as_ref().expect("verification metrics");

	assert_eq!(Verification.Shard_Roots.len(), 13);

	assert_eq!(Verification.Shard_Root_All, Root_All);

	assert_eq!(
		Verification.Certificate.as_ref().map(|Each| Each.Recorded),

		Some(2)
	);

	assert!(
		Verification
			.Certificate_Outcomes
			.iter()
			.any(|Each| Each.Name == "Cert.json" && Each.Passed),

		"{:?}",

		Verification.Certificate_Outcomes
	);

	assert!(Verification.Certificate_Outcome_Passed >= 1);

	assert!(
		Verification.Certificate_Outcome_Hits
			+ Verification.Certificate_Outcome_Misses
			>= 1
	);

	let JSONL = LibraryMaintain::Performance::Metrics::Render_JSONL(&Report);

	assert!(
		JSONL
			.lines()
			.any(|Each| Each.contains("\"kind\":\"certificate-outcome\""))
	);

	assert!(
		JSONL.lines().any(|Each| Each.contains("\"kind\":\"certificate\""))
	);

	assert_eq!(
		JSONL
			.lines()
			.filter(|Each| Each.contains("\"kind\":\"shard-root\""))
			.count(),

		13
	);

	assert_eq!(
		JSONL
			.lines()
			.filter(|Each| Each.contains("\"kind\":\"certificate-row\""))
			.count(),

		1
	);

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"certificate-row\"")

			&& Each.contains("Cert.json")
	}));

	assert!(Store::Shard::Seal::All::Fn(&Store_Path).expect("seal all") > 0);

	let Shard_Results =
		Provenance::Shard::Verify(&Root, true).expect("shard verify");

	assert!(Shard_Results.iter().all(|Each| Each.Passed));

	let Report_JSON = Provenance::Shard::Report_JSON(&Root);

	assert_eq!(Report_JSON["shards"].as_array().map(Vec::len), Some(13));

	assert_eq!(Report_JSON["root_all"], Root_All);

	assert!(
		!Report_JSON["shard_outcomes"]
			.as_array()
			.expect("shard outcomes")
			.is_empty()
	);

	assert!(
		!Report_JSON["certificate_outcomes"]
			.as_array()
			.expect("certificate outcomes")
			.is_empty()
	);

	assert_eq!(Report_JSON["certificate_cache"]["Recorded"], 2);

	let Certificate_JSON =
		LibraryMaintain::Validate::Certificate::Outcomes_JSON(&Root);

	assert!(
		!Certificate_JSON["outcomes"]
			.as_array()
			.expect("certificate outcomes json")
			.is_empty()
	);

	assert_eq!(Certificate_JSON["collector"]["Recorded"], 2);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn ShardProvenanceGateCheckAndVerificationMetricsAreObservable() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("shard-provenance-gate-metrics");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",

		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	let Store_Path = Seed_Shard_Store(&Root);

	let Check = LibraryMaintain::Gate::Checks::Find("ShardProvenanceCheck")
		.expect("ShardProvenanceCheck row");

	assert!(Check.Needs_Root);

	assert!(
		!LibraryMaintain::Gate::Checks::Inputs("ShardProvenanceCheck")
			.is_empty()
	);

	assert!((Check.Run)(&Root).is_ok(), "a sealed store verifies clean");

	let Active_Shards = Provenance::Shard::Active_Names();

	assert_eq!(Active_Shards, LibraryMaintain::Validate::Shard::Names());

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Gate("ShardProvenanceCheck"),

		Active_Shards
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Store/Source/Contract/Service/Service.rs"
		),

		vec![String::from("Contract")]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Store/Source/Shard/Merkle.rs"
		),

		Active_Shards
	);

	assert!(!Provenance::Shard::Removed("Contract", &Active_Shards));

	assert!(Provenance::Shard::Removed("Retired", &Active_Shards));

	let Verify_JSON = Provenance::Shard::Verify_JSON(&Root, true);

	assert_eq!(Verify_JSON["shards"].as_array().map(Vec::len), Some(13));

	assert!(
		Verify_JSON["root_all"].as_str().is_some_and(|Each| !Each.is_empty())
	);

	assert!(
		Verify_JSON["shards"]
			.as_array()
			.expect("shard results")
			.iter()
			.all(|Each| Each["passed"] == true)
	);

	let Sample = LibraryMaintain::Performance::Metrics::Verification_Sample(
		&Root, None, None, None,
	);

	let Report = LibraryMaintain::Performance::Metrics::Build(&Sample);

	let Verification =
		Report.Verification.as_ref().expect("verification metrics");

	assert_eq!(Verification.Shard_Roots.len(), 13);

	assert!(!Verification.Shard_Root_All.is_empty());

	let Contract = Verification
		.Shard_Provenance
		.iter()
		.find(|Each| Each.Shard == "Contract")
		.expect("contract shard provenance row");

	assert!(!Contract.Root.is_empty());

	assert!(Contract.Runs >= 1);

	assert_eq!(
		Contract.Recomputed,

		Contract.Runs.saturating_sub(Contract.Hits)
	);

	assert_eq!(
		Verification.Shard_Provenance_Runs,

		Verification.Shard_Provenance.iter().map(|Each| Each.Runs).sum::<u64>()
	);

	let JSONL = LibraryMaintain::Performance::Metrics::Render_JSONL(&Report);

	assert!(
		JSONL
			.lines()
			.any(|Each| Each.contains("\"kind\":\"shard-provenance\""))
	);

	assert_eq!(
		JSONL
			.lines()
			.filter(|Each| Each.contains("\"kind\":\"shard-root\""))
			.count(),

		13
	);

	assert_eq!(
		JSONL
			.lines()
			.filter(|Each| Each.contains("\"kind\":\"certificate-row\""))
			.count(),

		Verification
			.Certificate
			.as_ref()
			.map(|Each| Each.Certificates.len())
			.unwrap_or(0)
	);

	// A direct write without resealing makes the dedicated gate check fail.
	Store::Contract::Command::Write(
		&Store_Path,

		&[Command_Row("test.command", 1), Command_Row("test.command.two", 2)],
	)
	.expect("mutate contract shard");

	let Failed = (Check.Run)(&Root).expect_err("an unsealed shard must fail");

	assert!(Failed.contains("shard provenance"), "{Failed}");

	// Changed Store/Shard and changed shard-table files select the gate row.
	for File in [
		"Substrate/Store/Source/Shard/Merkle.rs",

		"Substrate/Store/Source/Shard.rs",

		"Substrate/Store/Source/Contract/Service/Service.rs",

		"Target/Knowledge.redb#Contract.Command",

		"Element/Maintain/Configuration/Source/Provenance/Shard.rs",

		"Element/Maintain/Configuration/Source/Gate/Checks.rs",
	] {
		let Plan = LibraryMaintain::Validate::Select::Build_With_Changed(
			&Root,

			&LibraryMaintain::Validate::Select::Request {
				Changed: true,

				..Default::default()
			},

			vec![String::from(File)],
		)
		.expect("impact plan");

		assert!(
			Plan.Gates.iter().any(|Each| Each.Name == "ShardProvenanceCheck"),

			"{File} must select ShardProvenanceCheck: {:?}",

			Plan.Gates
		);
	}

	let Shard_Plan = LibraryMaintain::Validate::Select::Build_With_Changed(
		&Root,

		&LibraryMaintain::Validate::Select::Request {
			Shards: vec![String::from("Contract")],

			..Default::default()
		},

		Vec::new(),
	)
	.expect("explicit shard plan");

	assert_eq!(Shard_Plan.Shards.len(), 1);

	assert!(
		Shard_Plan.Gates.iter().any(|Each| Each.Name == "ShardProvenanceCheck"),

		"explicit shard Contract must select ShardProvenanceCheck: {:?}",

		Shard_Plan.Gates
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn ShardProvenanceReportsHandleAbsentAndUnreadableStore() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("shard-provenance-report-edges");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",

		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	LibraryMaintain::Performance::Metrics::Certificate::Clear();

	assert!(Provenance::Shard::Roots(&Root).expect("absent roots").is_empty());

	assert!(
		Provenance::Shard::Root_All(&Root).expect("absent root all").is_empty()
	);

	assert_eq!(
		Provenance::Shard::Snapshot(&Root).expect("absent snapshot"),

		(Vec::<(String, String)>::new(), String::new())
	);

	let Roots_JSON = Provenance::Shard::Roots_JSON(&Root);

	assert_eq!(Roots_JSON["shards"].as_array().map(Vec::len), Some(0));

	assert_eq!(Roots_JSON["root_all"], "");

	assert!(Roots_JSON.get("error").is_none());

	let Verify_JSON = Provenance::Shard::Verify_JSON(&Root, true);

	assert_eq!(Verify_JSON["shards"].as_array().map(Vec::len), Some(0));

	assert!(Verify_JSON.get("error").is_none());

	let Report_JSON = Provenance::Shard::Report_JSON(&Root);

	assert_eq!(Report_JSON["shards"].as_array().map(Vec::len), Some(0));

	assert_eq!(Report_JSON["shard_outcomes"].as_array().map(Vec::len), Some(0));

	assert_eq!(
		Report_JSON["certificate_outcomes"].as_array().map(Vec::len),

		Some(0)
	);

	assert!(Report_JSON["certificate_cache"].is_null());

	assert!(Report_JSON.get("error").is_none());

	LibraryMaintain::Performance::Metrics::Certificate::Record(
		"Cert.json",

		LibraryMaintain::Performance::Metrics::Certificate::Event::Hit,
	);

	let Absent_With_Cache = Provenance::Shard::Report_JSON(&Root);

	assert!(Absent_With_Cache.get("error").is_none());

	assert_eq!(Absent_With_Cache["shards"].as_array().map(Vec::len), Some(0));

	assert_eq!(Absent_With_Cache["certificate_cache"]["Hits"], 1);

	LibraryMaintain::Performance::Metrics::Certificate::Clear();

	let Outcomes_JSON =
		LibraryMaintain::Validate::Certificate::Outcomes_JSON(&Root);

	assert_eq!(Outcomes_JSON["outcomes"].as_array().map(Vec::len), Some(0));

	assert!(Outcomes_JSON["collector"].is_null());

	let Sample = LibraryMaintain::Performance::Metrics::Verification_Sample(
		&Root, None, None, None,
	);

	let Report = LibraryMaintain::Performance::Metrics::Build(&Sample);

	assert!(Sample.Shard_Roots.is_empty());

	assert!(Sample.Shard_Root_All.is_empty());

	assert!(Sample.Certificate.is_none());

	assert!(Sample.Outcomes.is_empty());

	if let Some(Verification) = Report.Verification.as_ref() {
		assert!(Verification.Shard_Roots.is_empty());

		assert!(Verification.Shard_Root_All.is_empty());

		assert!(Verification.Certificate.is_none());

		assert!(Verification.Certificate_Outcomes.is_empty());

		assert!(
			Verification
				.Shard_Provenance
				.iter()
				.all(|Each| Each.Root.is_empty())
		);
	}

	let Check = LibraryMaintain::Gate::Checks::Find("ShardProvenanceCheck")
		.expect("ShardProvenanceCheck row");

	assert!(
		(Check.Run)(&Root).is_ok(),

		"absent store has no shard rows to fail"
	);

	std::fs::create_dir_all(Root.join("Target")).expect("target directory");

	std::fs::write(Root.join("Target/Knowledge.redb"), b"not a redb store")
		.expect("corrupt store file");

	assert!(Provenance::Shard::Roots(&Root).is_err());

	assert!(Provenance::Shard::Snapshot(&Root).is_err());

	let Corrupt_Roots = Provenance::Shard::Roots_JSON(&Root);

	assert!(
		Corrupt_Roots["error"].as_str().is_some_and(|Each| !Each.is_empty())
	);

	assert_eq!(Corrupt_Roots["root_all"], "");

	assert_eq!(Corrupt_Roots["shards"].as_array().map(Vec::len), Some(0));

	let Corrupt_Report = Provenance::Shard::Report_JSON(&Root);

	assert!(
		Corrupt_Report["error"].as_str().is_some_and(|Each| !Each.is_empty())
	);

	assert_eq!(Corrupt_Report["shards"].as_array().map(Vec::len), Some(0));

	assert_eq!(
		Corrupt_Report["shard_outcomes"].as_array().map(Vec::len),

		Some(0)
	);

	assert_eq!(
		Corrupt_Report["certificate_outcomes"].as_array().map(Vec::len),

		Some(0)
	);

	assert!(Corrupt_Report["certificate_cache"].is_null());

	LibraryMaintain::Performance::Metrics::Certificate::Record(
		"Cert.json",

		LibraryMaintain::Performance::Metrics::Certificate::Event::Miss,
	);

	let Corrupt_With_Cache = Provenance::Shard::Report_JSON(&Root);

	assert!(
		Corrupt_With_Cache["error"]
			.as_str()
			.is_some_and(|Each| !Each.is_empty())
	);

	assert_eq!(Corrupt_With_Cache["certificate_cache"]["Misses"], 1);

	LibraryMaintain::Performance::Metrics::Certificate::Clear();

	let Corrupt_Verify = Provenance::Shard::Verify_JSON(&Root, true);

	assert!(
		Corrupt_Verify["error"].as_str().is_some_and(|Each| !Each.is_empty())
	);

	assert_eq!(Corrupt_Verify["root_all"], "");

	assert_eq!(Corrupt_Verify["shards"].as_array().map(Vec::len), Some(0));

	let Corrupt_Sample =
		LibraryMaintain::Performance::Metrics::Verification_Sample(
			&Root, None, None, None,
		);

	assert!(Corrupt_Sample.Shard_Roots.is_empty());

	assert!(Corrupt_Sample.Shard_Root_All.is_empty());

	let Corrupt_Metrics =
		LibraryMaintain::Performance::Metrics::Build(&Corrupt_Sample);

	if let Some(Verification) = Corrupt_Metrics.Verification.as_ref() {
		assert!(Verification.Shard_Roots.is_empty());

		assert!(Verification.Shard_Root_All.is_empty());
	}

	let Corrupt_Check =
		(Check.Run)(&Root).expect_err("an unreadable store must fail");

	assert!(Corrupt_Check.contains("shard provenance"), "{Corrupt_Check}");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CertificateOutcomeRecheckBypassesCacheAndCollectorRecordsBypass() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("certificate-recheck-collector");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",

		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	LibraryMaintain::Performance::Metrics::Certificate::Clear();

	std::fs::write(Root.join("Input.txt"), "one\n").expect("write input");

	let Row = Hosted::Certificate::DigestRow::From_File(&Root, "Input.txt")
		.expect("input row");

	let Fresh = Verified_Certificate(vec![Row]);

	let Text = Hosted::Certificate::JSON(&Fresh).expect("render certificate");

	std::fs::write(Root.join("Cert.json"), &Text).expect("write certificate");

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain Test",

		"test/1",

		"Maintain.Test",

		"Maintain Test",
	);

	let Check = || {
		LibraryMaintain::Validate::Certificate::Verify_Certificate_With(
			&Root,

			"Cert.json",

			&Fresh,

			&Generator,

			|_: &Hosted::Certificate::DigestRow,

			 _: &Path|
			 -> Option<Result<(String, u64), String>> { None },
		)
	};

	{
		let _Recheck =
			Environment::Set::Fn("LAND_CERTIFICATE_OUTCOME_RECHECK", Some("1"));

		assert!(Check().is_empty());
	}

	let Recheck =
		LibraryMaintain::Performance::Metrics::Certificate::Snapshot()
			.expect("recheck collector");

	assert_eq!(
		(Recheck.Hits, Recheck.Misses, Recheck.Rechecks, Recheck.Recorded),

		(0, 0, 1, 0)
	);

	let Recheck_JSON =
		LibraryMaintain::Validate::Certificate::Outcomes_JSON(&Root);

	assert_eq!(Recheck_JSON["outcomes"].as_array().map(Vec::len), Some(0));

	assert_eq!(Recheck_JSON["collector"]["Rechecks"], 1);

	assert!(Check().is_empty());

	let Miss = LibraryMaintain::Performance::Metrics::Certificate::Snapshot()
		.expect("miss collector");

	assert_eq!(
		(Miss.Hits, Miss.Misses, Miss.Rechecks, Miss.Recorded),

		(0, 1, 1, 1)
	);

	assert!(Check().is_empty());

	let Hit = LibraryMaintain::Performance::Metrics::Certificate::Snapshot()
		.expect("hit collector");

	assert_eq!(
		(Hit.Hits, Hit.Misses, Hit.Rechecks, Hit.Recorded),

		(1, 1, 1, 1)
	);

	let Outcomes = LibraryMaintain::Validate::Certificate::Outcomes_JSON(&Root);

	assert_eq!(Outcomes["outcomes"].as_array().map(Vec::len), Some(1));

	assert_eq!(Outcomes["outcomes"][0]["passed"], true);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn WatchAndPipelineReportImpactAlignsWithShardAndCertificateProjections() {

	let Shard = serde_json::json!({
		"certificate_cache": serde_json::Value::Null,

		"certificate_outcomes": [],

		"error": "unreadable",

		"root_all": "",

		"shard_outcomes": [],

		"shards": [],
	});

	let Certificate = serde_json::json!({
		"collector": serde_json::Value::Null,

		"outcomes": [],
	});

	let mut Closure = LibraryMaintain::Validate::Impact::Closure::Empty(
		LibraryMaintain::Validate::Select::Mode::Full,
	);

	Closure.Owners.push(String::from("Maintain"));

	let Pipeline = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: Some(Closure.clone()),

		Shard_Provenance: Some(Shard.clone()),

		Certificate_Outcomes: Some(Certificate.clone()),
	};

	let Pipeline_Json = Pipeline.To_JSON();

	assert_eq!(Pipeline_Json["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Pipeline_Json["shard_provenance"]["error"], "unreadable");

	assert!(Pipeline_Json["certificate_outcomes"]["outcomes"].is_array());

	let Pipeline_Lines: Vec<serde_json::Value> = Pipeline
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Pipeline_Lines.len(), 3);

	assert_eq!(
		Pipeline_Lines
			.iter()
			.filter(|Each| Each["kind"] == "shard-provenance")
			.count(),

		1
	);

	assert_eq!(
		Pipeline_Lines
			.iter()
			.filter(|Each| Each["kind"] == "certificate-outcomes")
			.count(),

		1
	);

	assert_eq!(Pipeline_Lines[0]["kind"], "savings");

	assert_eq!(Pipeline_Lines[0]["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Pipeline_Lines[0]["shard_provenance"]["error"], "unreadable");

	let Pipeline_Row =
		LibraryMaintain::Performance::Metrics::Pipeline_Row::From_Report(
			&Pipeline,
		);

	assert_eq!(Pipeline_Row.Shard_Provenance.as_ref(), Some(&Shard));

	assert_eq!(Pipeline_Row.Certificate_Outcomes.as_ref(), Some(&Certificate));

	let Pipeline_Detail =
		LibraryMaintain::Performance::Command::Pipeline_Row_Detail_Text(
			&Pipeline_Row,
		);

	assert_eq!(Pipeline_Detail.len(), 3);

	assert!(Pipeline_Detail[0].starts_with("  pipeline: "));

	assert!(Pipeline_Detail[1].starts_with("  pipeline-savings: "));

	assert_eq!(
		Pipeline_Detail[2],

		"    pipeline-shard-provenance-error unreadable"
	);

	let Pipeline_Text =
		LibraryMaintain::Performance::Command::Pipeline_Row_Text(&Pipeline_Row);

	assert_eq!(Pipeline_Text.len(), 3);

	assert!(Pipeline_Text[0].contains("pipeline-impact:"));

	assert!(Pipeline_Text[1].contains("pipeline-shard-provenance:"));

	assert!(Pipeline_Text[1].contains("roots=0"));

	assert!(Pipeline_Text[1].contains("certificate_cache=false"));

	assert!(Pipeline_Text[2].contains("pipeline-certificate-outcomes:"));

	assert!(Pipeline_Text[2].contains("rows=0"));

	assert!(Pipeline_Text[2].contains("collector=false"));

	assert!(
		!Pipeline_Text
			.iter()
			.any(|Each| Each.contains("pipeline-verification-prune"))
	);

	let Metrics_Report = LibraryMaintain::Performance::Metrics::Build(
		&LibraryMaintain::Performance::Metrics::Sample {
			Pipeline: Some(Pipeline_Row.clone()),

			..Default::default()
		},
	);

	let Metrics_JSONL =
		LibraryMaintain::Performance::Metrics::Render_JSONL(&Metrics_Report);

	assert!(
		Metrics_JSONL
			.lines()
			.any(|Each| Each.contains("\"kind\":\"pipeline-savings\""))
	);

	assert!(Metrics_JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline\"")

			&& Each.contains("\"Shard_Provenance\"")

			&& Each.contains("\"Certificate_Outcomes\"")

			&& Each.contains("\"error\":\"unreadable\"")
	}));

	assert_eq!(
		Metrics_JSONL
			.lines()
			.filter(|Each| Each.contains("\"kind\":\"pipeline-impact\""))
			.count(),

		1
	);

	assert_eq!(
		Metrics_JSONL
			.lines()
			.filter(|Each| {
				Each.contains("\"kind\":\"pipeline-shard-provenance\"")
			})
			.count(),

		1
	);

	assert_eq!(
		Metrics_JSONL
			.lines()
			.filter(|Each| {
				Each.contains("\"kind\":\"pipeline-certificate-outcomes\"")
			})
			.count(),

		1
	);

	assert!(
		!Metrics_JSONL.lines().any(|Each| {
			Each.contains("\"kind\":\"pipeline-verification-prune\"")
		})
	);

	assert!(Metrics_JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline-shard-provenance\"")

			&& Each.contains("\"error\":\"unreadable\"")
	}));

	assert!(Metrics_JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline-certificate-outcomes\"")

			&& Each.contains("\"outcomes\":[]")
	}));

	let Report = LibraryMaintain::Build::Watch::Report {
		Dry_Run: false,

		Stages: 0,

		Pipeline: Some(Pipeline),

		Verification: Vec::new(),

		Tests: LibraryMaintain::Test::Impact::Summary::default(),

		Passed: true,

		Verification_Prune: None,

		Impact: Some(Closure),

		Shard_Provenance: Some(Shard),

		Certificate_Outcomes: Some(Certificate),
	};

	let Watch_Json = Report.To_JSON();

	assert_eq!(Watch_Json["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Watch_Json["shard_provenance"]["error"], "unreadable");

	assert!(Watch_Json["certificate_outcomes"]["outcomes"].is_array());

	assert_eq!(
		Watch_Json["pipeline"]["shard_provenance"]["error"],

		"unreadable"
	);

	let Lines: Vec<serde_json::Value> = Report
		.To_JSONL()
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("canonical json line"))
		.collect();

	assert_eq!(Lines.len(), 4);

	let Kinds: Vec<&str> =
		Lines.iter().map(|Each| Each["kind"].as_str().unwrap_or("")).collect();

	assert_eq!(
		Kinds,

		vec!["watch", "shard-provenance", "certificate-outcomes", "impact"]
	);

	assert_eq!(Lines[0]["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Lines[0]["shard_provenance"]["error"], "unreadable");
}

#[test]
fn PerformanceMetricsFoldRetiredShardStageRowsWithEmptyRoot() {

	let Stage = Hosted::Stage::Record::From(
		"Maintain.Provenance.Shard.Retired",

		"Element/Maintain/Configuration/Source/Provenance/Shard.rs",

		Hosted::Stage::Measured { Wall_Millis: 7, ..Default::default() },

		Hosted::Stage::Detail::New(
			Hosted::Stage::Cache_Status::Miss,

			Hosted::Stage::Why_Rebuilt::Cold,
		),
	);

	let Sample = LibraryMaintain::Performance::Metrics::Sample {
		Stages: vec![Stage],

		..Default::default()
	};

	let Report = LibraryMaintain::Performance::Metrics::Build(&Sample);

	let Verification =
		Report.Verification.as_ref().expect("verification metrics");

	let Retired = Verification
		.Shard_Provenance
		.iter()
		.find(|Each| Each.Shard == "Retired")
		.expect("retired shard provenance row");

	assert!(Retired.Root.is_empty());

	assert_eq!(Retired.Runs, 1);

	assert_eq!(Retired.Misses, 1);

	assert_eq!(Retired.Recomputed, 1);

	assert_eq!(Verification.Shard_Provenance_Runs, 1);

	assert_eq!(Verification.Shard_Provenance_Recomputed, 1);

	assert_eq!(Verification.Shard_Provenance_Wall_Millis, 7);

	let JSONL = LibraryMaintain::Performance::Metrics::Render_JSONL(&Report);

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"shard-provenance\"")

			&& Each.contains("Retired")
	}));

	let Stage_Lines =
		LibraryMaintain::Performance::Command::Stage_Row_Detail_Text(
			&Report.Stages[0],
		);

	assert_eq!(Stage_Lines.len(), 2);

	assert!(
		Stage_Lines[0]
			.contains("stage-detail Maintain.Provenance.Shard.Retired")
	);

	assert!(Stage_Lines[1].contains("reason=cold count=1"));
}

#[test]
fn PerformanceMetricsProjectFailedCertificateOutcomeRows() {

	let Failed = LibraryMaintain::Validate::Incremental::Outcome_Row {
		Stage: LibraryMaintain::Validate::Certificate::Stage.to_string(),

		Name: String::from("Failed.json"),

		Namespace: String::from("maintain-validate-certificate"),

		Generator: String::from("gen"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: String::from("output"),

		Passed: false,

		Cache: Hosted::Stage::Cache_Status::Miss,

		Why: Hosted::Stage::Why_Rebuilt::Input_Changed,
	};

	let Sample = LibraryMaintain::Performance::Metrics::Sample {
		Outcomes: vec![Failed],

		..Default::default()
	};

	let Report = LibraryMaintain::Performance::Metrics::Build(&Sample);

	let Verification =
		Report.Verification.as_ref().expect("verification metrics");

	assert_eq!(Verification.Certificate_Outcomes.len(), 1);

	assert_eq!(Verification.Certificate_Outcomes[0].Name, "Failed.json");

	assert!(!Verification.Certificate_Outcomes[0].Passed);

	assert_eq!(Verification.Certificate_Outcome_Hits, 0);

	assert_eq!(Verification.Certificate_Outcome_Misses, 1);

	assert_eq!(Verification.Certificate_Outcome_Passed, 0);

	assert_eq!(Verification.Certificate_Outcome_Failed, 1);

	let JSONL = LibraryMaintain::Performance::Metrics::Render_JSONL(&Report);

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"certificate-outcome\"")

			&& Each.contains("Failed.json")

			&& Each.contains("\"Passed\":false")
	}));
}

#[test]
fn PipelineRowDetailTextProjectsShardRootsOutcomesAndCertificateCollectors() {

	let Shard = serde_json::json!({
		"certificate_cache": {
			"Certificates": [{"Name": "Cert.json"}],

			"Hits": 2,

			"Misses": 1,

			"Rechecks": 0,

			"Recorded": 1
		},

		"certificate_outcomes": [{
			"cache": "hit",

			"name": "Cert.json",

			"namespace": "maintain-validate-certificate",

			"passed": true,

			"stage": "Maintain.Validate.Certificate",

			"why": "current"
		}],

		"root_all": "root-all",

		"shard_outcomes": [{
			"cache": "hit",

			"name": "Contract",

			"namespace": "maintain-provenance-shard",

			"passed": true,

			"stage": "Maintain.Provenance.Shard",

			"why": "current"
		}],

		"shards": [{"root": "root-contract", "shard": "Contract"}]
	});

	let Certificate = serde_json::json!({
		"collector": {
			"Certificates": [{"Name": "Cert.json"}],

			"Hits": 2,

			"Misses": 1,

			"Rechecks": 0,

			"Recorded": 1
		},

		"outcomes": [{
			"cache": "hit",

			"name": "Cert.json",

			"namespace": "maintain-validate-certificate",

			"passed": true,

			"stage": "Maintain.Validate.Certificate",

			"why": "current"
		}]
	});

	let Pipeline = LibraryMaintain::Build::Pipeline::Report {
		Selection: None,

		Stages: Vec::new(),

		Passed: true,

		Bypass: false,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: Some(Shard),

		Certificate_Outcomes: Some(Certificate),
	};

	let Row = LibraryMaintain::Performance::Metrics::Pipeline_Row::From_Report(
		&Pipeline,
	);

	let Detail =
		LibraryMaintain::Performance::Command::Pipeline_Row_Detail_Text(&Row);

	assert!(Detail.iter().any(|Each| {
		Each.as_str()

			== "    pipeline-shard-provenance-root-all root_all=root-all"
	}));

	assert!(Detail.iter().any(|Each| {
		Each.as_str()

			== "    pipeline-shard-provenance-root shard=Contract root=root-contract"
	}));

	assert!(Detail.iter().any(|Each| {
		Each.as_str()

			== "    pipeline-shard-outcome stage=Maintain.Provenance.Shard name=Contract namespace=maintain-provenance-shard cache=hit why=current passed=true"
	}));

	assert_eq!(
		Detail
			.iter()
			.filter(|Each| Each.contains("pipeline-certificate-outcome "))
			.count(),

		2
	);

	assert!(Detail.iter().any(|Each| {
		Each.as_str()

			== "    pipeline-certificate-cache hits=2 misses=1 rechecks=0 recorded=1 certificates=1"
	}));

	assert!(Detail.iter().any(|Each| {
		Each.as_str()

			== "    pipeline-certificate-collector hits=2 misses=1 rechecks=0 recorded=1 certificates=1"
	}));

	let Metrics_Report = LibraryMaintain::Performance::Metrics::Build(
		&LibraryMaintain::Performance::Metrics::Sample {
			Pipeline: Some(Row.clone()),

			..Default::default()
		},
	);

	let JSONL =
		LibraryMaintain::Performance::Metrics::Render_JSONL(&Metrics_Report);

	for (Kind, Count) in [
		("pipeline-shard-provenance", 1),

		("pipeline-certificate-outcomes", 1),

		("pipeline-shard-root", 1),

		("pipeline-shard-outcome", 1),

		("pipeline-certificate-outcome", 2),

		("pipeline-certificate-cache", 1),

		("pipeline-certificate-cache-row", 1),

		("pipeline-certificate-collector", 1),

		("pipeline-certificate-collector-row", 1),
	] {
		assert_eq!(
			JSONL
				.lines()
				.filter(|Each| Each.contains(&format!("\"kind\":\"{Kind}\"")))
				.count(),

			Count,

			"{Kind}"
		);
	}

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline-shard-root\"")

			&& Each.contains("\"root\":\"root-contract\"")

			&& Each.contains("\"shard\":\"Contract\"")
	}));

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline-certificate-cache-row\"")

			&& Each.contains("\"Name\":\"Cert.json\"")
	}));
}

#[test]
fn ProvenanceCheckCertificateOutcomeStaysUnrecordedUnderBypass() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("provenance-certificate-bypass");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",

		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	let mut Ledger = Ledger(&Root);

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Test Producer",

		"1.0.0",

		"Test.Domain",

		"cargo run -q -p Maintain -- Test",
	);

	let Key = Hosted::Derivation::Key::Of(&[b"provenance-certificate-bypass"]);

	let Certificate = Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Write(
		&Root.join("Element/Test/Certificate.json"),

		&Hosted::Provenance::Emit::JSON(&Certificate).expect("certificate"),
	);

	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].Certificate =
			String::from("Element/Test/Certificate.json");

		Ledger.Generators[0].CertificatePolicy = String::from("Canonical");

		Ledger.Generators[0].Outputs = vec![
			String::from("Element/Test/Output.rs"),
			String::from("Element/Test/Certificate.json"),
		];
	});

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	Provenance::Manifest::Write(&Root, &Manifest).expect("write manifest");

	{
		let _Bypass =
			LibraryMaintain::Validate::Incremental::Bypass_Scope::Enter();

		let Findings =
			Provenance::Check::Fn_From(&Root, &Ledger).expect("bypass check");

		assert!(Findings.is_empty(), "{Findings:?}");
	}

	let Bypass_Outcomes =
		LibraryMaintain::Validate::Incremental::Outcomes(&Root);

	assert!(
		!Bypass_Outcomes
			.iter()
			.any(|Each| Each.Stage == "Maintain.Provenance.Certificate")
	);

	let Findings =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("cached check");

	assert!(Findings.is_empty(), "{Findings:?}");

	let Outcomes = LibraryMaintain::Validate::Incremental::Outcomes(&Root);

	assert_eq!(
		Outcomes
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Provenance.Certificate")
			.count(),

		1
	);

	assert!(Outcomes.iter().any(|Each| {
		Each.Stage == "Maintain.Provenance.Certificate"
			&& Each.Name == "Test.Generator"
			&& Each.Passed
	}));

	let _ = std::fs::remove_dir_all(&Root);
}

use TestSupport::Environment;
