//! # Test::Provenance: generated-artifact provenance, digests and freshness
//!
//! ## Contract
//!
//! - `ManifestCoversEveryLedgerRow`: the computed manifest is built from
//!   every non-retired generator and every declared artifact row, with real
//!   metadata and canonical digests.
//! - `DigestsAreRealSHA256`: file, directory, glob and symbolic classification
//!   follow the documented canonical forms and a known SHA-256 vector.
//! - `CheckReportsStaleDriftedMissingAndHeaderFindings`: a fresh
//!   certificate-backed scratch tree passes; certificate freshness reports an
//!   input change as `StaleInput`, an output change as `DriftedOutput` and a
//!   removed output as `MissingOutput`, a wrong banner is `HeaderMismatch`, and
//!   every finding carries the row's regeneration command.
//! - `HostedProvenanceParsesVersionedBanners`: the shared banner parser and
//!   matcher accept unversioned banners and require the exact version when a
//!   banner carries one.
//! - `EveryDeclaredStoreSelectorResolvesToARealTableDigest`: every declared
//!   `Target/Knowledge.redb#<Section>` ledger input resolves to a real 64-hex
//!   table digest instead of `Missing`.
//! - `StoreSelectorsDigestTheirTypedTableRows`: every typed `Store` family
//!   selector resolves to its table's canonical JSON row digest and changes
//!   `Declared::Inputs_Digest::Fn` when that table changes; another plan row leaves
//!   `Build.Plan.Editor` unchanged.
//! - `DriftVerifyWithResolvesStoreSectionCertificateRows`: canonical
//!   `Drift::Declaration::Verify::Fn` reports store-backed section inputs as
//!   missing, while `Drift::Declaration::Verify_With::Fn` with
//!   `Resolve_Certificate_Row` verifies the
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
//!   (hit/miss/recheck/recorded), `Performance::Metrics::Build::Fn`
//!   `Verification` shard roots/certificate outcome rows/JSONL lines (including
//!   13 `kind=shard-root` sub-row lines and one `kind=certificate-row` line for
//!   Cert.json), and `Provenance::Shard::Report_JSON` /
//!   `Validate::Certificate::Outcomes_JSON`.
//! - `ShardProvenanceGateCheckAndVerificationMetricsAreObservable`: the
//!   `ShardProvenanceCheck` Gate::Checks row verifies a sealed store, fails on
//!   an unsealed shard, is selected by changed Store/Shard and shard-table
//!   files, changed `Target/Knowledge.redb#<Section>` selectors, the declared
//!   Provenance/Shard and Gate/Checks sources, and explicit `--Shard Contract`;
//!   `Validate::Shard::Of_Gate`/`Of_Path` map the row and shard files to all
//!   shards, `Active_Names`/`Removed` follow the closed taxonomy, and
//!   `Performance::Metrics::Sample::Verification::Fn` exposes per-shard roots
//!   and `Maintain.Provenance.Shard.<Shard>` hit/miss/recomputed rows, with 13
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
//!   duplicating lines;
//!   `Performance::Metrics::Pipeline::Row::Struct::From_Report` preserves the
//!   same Shard_Provenance/Certificate_Outcomes snapshots and
//!   `Performance::Command::Pipeline_Row_Detail_Text` emits
//!   pipeline/pipeline-savings plus the pipeline-shard-provenance-error line
//!   for the unreadable fixture, and `Pipeline_Row_Text` emits the
//!   pipeline-impact, pipeline-shard-provenance and
//!   pipeline-certificate-outcomes lines in order without fabricating a
//!   pipeline-verification-prune line when prune is None;
//!   Performance::Metrics::Render::JSONL::Fn emits the kind=pipeline row
//!   carrying Shard_Provenance/Certificate_Outcomes (with the error marker),
//!   plus pipeline-savings and one each of pipeline-impact,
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
//!   exact counts from the JSON objects;
//!   Performance::Metrics::Render::JSONL::Fn emits the matching additive
//!   per-row kinds (pipeline-shard-root/outcome, pipeline-certificate-outcome
//!   x2, pipeline-certificate-cache/cache-row,
//!   pipeline-certificate-collector/collector-row) beside the aggregate lines.
//!
//! ## Limits
//!
//! - Certificate freshness proves recorded certificate bytes changed since the
//!   certificate was written; semantic invariants stay with each generator's
//!   own check, and no provenance manifest is persisted in the derived store.
//!
//! Because: provenance findings are only trustworthy if every canonical
//! certificate's recorded digests and every declared output banner are real
//! and every stale, drifted, missing or mis-bannered output is reported with
//! the exact command that fixes it.
//!
//! Test harness: `Support` (`Ledger`: `Assert_Table_Selector_Changes`, `Ledger`,
//! `Rewrite_Ledger`, `Scratch`, `Write`; `Shard`: `Certificate_Outcomes`,
//! `Command_Row`, `Constant_Row`, `Seed_Shard_Store`, `Service_Row`,
//! `Shard_Certificate`, `Verified_Certificate`) holds the shared helpers; each
//! leaf imports them in its footer.
//!
//! The target is a router: `Coverage`, `Digest`, `Drift`, `Manifest`, `Metrics`,
//! `Shard` and `Support` declare one module per leaf.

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

#[path = "Provenance/Coverage.rs"]
pub mod Coverage;

#[path = "Provenance/Digest.rs"]
pub mod Digest;

#[path = "Provenance/Drift.rs"]
pub mod Drift;

#[path = "Provenance/Manifest.rs"]
pub mod Manifest;

#[path = "Provenance/Metrics.rs"]
pub mod Metrics;

#[path = "Provenance/Shard.rs"]
pub mod Shard;

#[path = "Provenance/Support.rs"]
pub mod Support;
