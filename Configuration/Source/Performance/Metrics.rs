//! # Performance::Metrics: one observability projection over existing cache, stage, fact-scan, selection and execution telemetry
//!
//! ## Contract
//!
//! - `Report::Schema::Const`: the unified metrics report schema tag
//!   (`land.performance.metrics/1`).
//! - `Sample::Input::Struct`: the typed inputs read from existing owners, never
//!   a second telemetry source: `Stages` (`Hosted::Stage::Record` rows from
//!   stage trace JSONL), `Cache` (`Hosted::Cache::Metrics::Snapshot`, the one
//!   shared process-local cache and compaction counter set), `Shards`
//!   (`Hosted::Cache::Metrics::Shards()`, per-shard fact-cache compaction/GC/
//!   migration/rollback/isolation rows projected into `Cache.Shards` while the
//!   aggregate GC/migration/isolation counters stay on `Cache`), `Cache_Layout`
//!   (per-family rows from `Hosted::Cache::Layout::All()` measured through
//!   `Hosted::Cache::Usage::Scan` and `Hosted::Cache::Metadata::Read`: root
//!   presence, entries/objects/trees/leases/bytes, collection counts and last
//!   removals), `Fact_Scan` (`Hosted::FactScan::Stats::Struct`), `Side_Pass`
//!   (`Rest::CLI::Run::Inspect::Fact::SidePassCache::Summary`: the Rest-owned
//!   side-pass cache hits/misses/derived/published/pruned counters), `Scan`
//!   (`Hosted::Scan::Metrics::Snapshot`, the shared scanner cache counters),
//!   `Execution` (`Hosted::Execution::Metrics::Snapshot`), `Documentation` (the
//!   shared `PerformanceDocumentation` process-local collector: Template
//!   index/card, Manual tree/page/icon and CoverageMatrix `--Fix` cache
//!   hit/miss/why/reused pages/cards), `Selection::Counts::Struct` (counts from
//!   `Validate::Select::Plan` through
//!   `Selection::Counts::Struct::From_Plan`/`For_Plan`/
//!   `For_Request`/`Full_With_Impact`, plus optional
//!   `Selection::Impact::Struct` closure counts through
//!   `Selection::Counts::Struct::With_Closure`), `Test`
//!   (`Selection::Test::Struct` from `Test::Impact::Plan`/`Summary`: selection
//!   vs executed/cached/failed, Full/Release flags, negative controls) and
//!   `Outcomes` (`Validate::Incremental::Outcomes` shared verification ledger
//!   rows) and `Pipeline` (`Pipeline::Row::Struct` from one
//!   `Build::Pipeline::Report`). `Package` is the shared
//!   `Performance::Metrics::Package` process-local collector (copy/stage cache
//!   hit/repair/miss/skip/uncached, why-rebuilt, Reused/Copied/Removed counts
//!   and bytes, copy/stage wall milliseconds); `Maintain.Package` and
//!   `Maintain.Package.Copy` Stage rows are folded into the same row only when
//!   no collector row is supplied, so process-local and trace-only reports
//!   never double count; the uncached `Maintain.Package.CachePrune` maintenance
//!   row stays its own Stage row. `Package_Prune` is the last completed
//!   `Build::Package::Cache::Prune_Report` snapshot (scanned/kept/pruned/
//!   corrupt/failed/objects removed/reclaimed bytes and cross-owner
//!   `Invalidated`), fed from `Build::Package::Cache::Last_Prune()`.
//!   `Verification` aggregates the `Maintain.Test` stage rows (hits, misses,
//!   uncached, failed reruns, why-rebuilt, wall time, shard-origin runs from
//!   the `Test/Shard.rs` owner), the test selection summary, the parallel shard
//!   lanes and the shared ledger outcome counts by stage family. It also folds
//!   per-shard `Store::Shard` Merkle roots and
//!   `Maintain.Provenance.Shard.<Shard>` stage runs (hits/misses/uncached/
//!   recomputed/failed/wall) into `Shard_Roots`/`Shard_Root_All`/
//!   `Shard_Provenance`, and the `Maintain.Validate.Certificate` ledger rows
//!   plus the process-local `Performance::Metrics::Certificate` collector
//!   (hit/miss/recheck/recorded events) into `Certificate_Outcomes` and
//!   `Certificate`.
//! - `Build::Fn(&Sample::Input::Struct) -> Report::Row::Struct`: the one
//!   aggregation: per `(Stage, Owner)` cache hit/repair/miss/skip/uncached
//!   counts, why-rebuilt counts, wall/CPU/ peak timings and hit/rebuild wall
//!   split; shared cache and compaction counters; fact scan counters (including
//!   per-file index hits/misses/ updates, removals, renames and phase timings);
//!   Gate/Validate selection counts and outcome reuse; documentation cache
//!   hit/miss/why and reused/rendered pages/cards/icons (folding
//!   `Maintain.Documentation*` Stage rows into the same row); package
//!   copy/stage cache/reuse/copy/wall metrics and package prune/invalidation
//!   snapshot; execution lane snapshots; and build fan-out (`Stages`, `Owners`,
//!   `Runs`, `Failed`).
//! - `Render::JSON::Fn(&Report::Row::Struct) -> String`: deterministic pretty
//!   JSON with trailing newline; `Render::JSONL::Fn(&Report::Row::Struct) ->
//!   String`: one canonical JSON object per metric row (`kind`: `stage`, `why`,
//!   `pipeline-stage`, `cache`, `cache-layout`, `fact-scan`, `scan`,
//!   `side-pass`, `documentation`, `selection`, `verification`, `pipeline`,
//!   `test`, `package`, `package-prune`, `execution`, `fanout`) in
//!   deterministic order. `Render::Line::Fn(Kind, Value)` is the one JSONL row
//!   helper shared with `Build::Pipeline::Report::To_JSONL`.
//! - `Stage::Cache_Counts::Struct`, `Stage::Outcome_Row::Struct`,
//!   `Stage::Outcome_Savings::Fn`: the one stage cache-decision/savings
//!   aggregation owner. `Savings::Run::Fn`, the
//!   `Build::Pipeline::Report::Cache_Savings` per-run projection and
//!   `Pipeline::Savings::Struct::From_Rows` all derive from it;
//!   `Build::Pipeline::Report` remains the per-run stage-status owner
//!   (`ran`/`resumed`/`failed`/`detail`) and never re-implements the counts.
//! - `Pipeline::Row::Struct` / `Pipeline::Stage_Row::Struct` /
//!   `Pipeline::Savings::Struct`: the shared metrics projection of one
//!   `Build::Pipeline::Report` (selection, pass flag, summary, typed savings
//!   and per-stage status/cache/why/detail rows).
//!   `Pipeline::Row::Struct::From_Report` projects the report without
//!   recomputing statuses or savings and carries `Bypass` (full/release/forced
//!   runs); `Emit::Pipeline::Fn(Root, &Report::Row::Struct)` stores the metrics
//!   report with that projection and the report's own
//!   `Verification_Prune`/`Impact` context in the existing
//!   `performance/metrics-report` slot and is best effort for pipeline callers.
//! - Release/bypass test selections clear the top-level `Verification_Prune`
//!   and `Package_Prune` snapshots in `Emit::Verification::Fn` (no verification
//!   maintenance or package-cache auto-prune ran) instead of carrying a
//!   previous process-wide `Last_Prune`; `Emit::Pipeline::Fn` also clears
//!   `Package_Prune` for a `Bypass` pipeline report. The stored Pipeline row
//!   and its own `Verification_Prune: None` are preserved. Callers without a
//!   `Selection::Test::Struct` (Gate under an active bypass scope or a CLI Test
//!   scenario Full/Release run) pass an explicit bypass flag through
//!   `Emit::Process::With_Bypass`/`Emit::Verification::With_Bypass`; the
//!   original `Emit::Process::Fn`/`Emit::Verification::Fn` signatures and all
//!   JSON/JSONL keys are unchanged.
//! - `Store::Report::Write`/`Store::Report::Read`/`Store::Baseline::Write`/
//!   `Store::Baseline::Read`: store the typed report in the existing
//!   `performance` stage-cache namespace (`metrics-report`, `metrics-baseline`)
//!   through `PerformanceCore::Store`; no JSON file, store kind or second cache
//!   is created.
//! - `Check::Fn(Root) -> Result<(), String>`: when both stored entries exist,
//!   evaluates the relative budgets in `Performance::Metrics::Budget` and fails
//!   only on `Regressed` rows; a missing report or baseline is no data, not a
//!   regression. Called by `Performance::Gate::Check` and `Performance
//!   --Check`.
//! - `Sample::Traces::Load(&[PathBuf]) -> Result<Vec<Hosted::Stage::Record>,
//!   String>`: reads existing stage trace JSONL files through
//!   `Hosted::Stage::Read_Trace`.
//! - `Pipeline::Savings::Struct` / `Stage::Outcome_Savings::Fn` /
//!   `Pipeline::Stage_Row::Struct` / `Pipeline::Row::Struct`: the one
//!   projection of a `Build::Pipeline::Report` into typed stage
//!   status/cache/why rows and savings (`Pipeline::Row::Struct::From_Report`)
//!   plus additive `Verification_Prune`/`Impact` and
//!   `Shard_Provenance`/`Certificate_Outcomes` context projected from the
//!   pipeline report; `Emit::Process::Fn` / `Emit::Verification::Fn` carry the
//!   stored `Pipeline` row from `Store::Report::Read` when their sample has
//!   none, so a later verification/test emit never drops the pipeline rows
//!   written earlier in the same run; `Build::Pipeline::Report::Cache_Savings`
//!   and `To_JSONL` delegate here and to `Render::Line::Fn`, and
//!   `Emit::Pipeline::Fn(Root, &Report::Row::Struct)` stores the pipeline row
//!   together with the process telemetry in `performance/metrics-report`.
//! - `Sample::Process::Fn` / `Emit::Process::Fn`: build a process-local sample
//!   from the stage ring, `Hosted::Cache::Metrics::Shared`,
//!   `Hosted::Scan::Metrics::Snapshot`, `PerformanceDocumentation::Snapshot`,
//!   execution lanes and `Hosted::FactScan::Metrics::Shared().Snapshot()` when
//!   no explicit `Fact_Scan` statistics are supplied, plus
//!   `Performance::Metrics::Package::Snapshot()` and
//!   `Build::Package::Cache::Last_Prune()`; `Emit::Process::Fn` enriches the
//!   sample with `Validate::Incremental::Outcomes(Root)` and stores the report
//!   in the existing `performance/metrics-report` slot.
//!   `Sample::Verification::Fn` and `Emit::Verification::Fn` reuse
//!   `Sample::Process::Fn` plus test selection and parallel lane counts instead
//!   of a second sample builder. `Sample::Verification::Fn` /
//!   `Emit::Verification::Fn` add the shared `Validate::Incremental::Outcomes`
//!   ledger view, the `Selection::Test::Struct` counts and the parallel lane
//!   count.
//! - `MUST` be pure aggregation plus the existing cache-manager storage: no
//!   timers, builds, launches, host-specific absolute thresholds or parallel
//!   telemetry schema.
//!
//! ## Limits
//!
//! - Process-local cache, compaction and execution counters are snapshots of
//!   one process; cross-process comparisons pair reports from the same run
//!   class. Fact scan counters are producer-supplied; a producer without a
//!   pre-pass leaves `Symbols_*` zero.
//! - Stage rows without records produce no stage rows; `Fanout` is zero and
//!   stage-derived budgets are `Incomparable` until a trace is recorded.
//! - `Render::JSONL::Fn` emits both the nested `why` rows of a stage line and
//!   one flat `kind=why` line per `(Stage, Owner, Reason)` for direct
//!   filtering.
//! - `Cache_Layout` rows cover every `Hosted::Cache::Layout::All()` family at
//!   `Root`: presence and usage come from `Usage::Scan` and collection counts
//!   from `Metadata::Read`. Families whose collection is owner-specific and
//!   does not write the shared file-cache metadata report `Collects` and
//!   `Last_*` as zero while usage and presence stay accurate: the Fact redb
//!   store (GC/compaction/corruption live on `Fact_Scan` and `Cache.Shards`),
//!   the scanner cache (`Scan::Struct`), and the Rest test-compile cache
//!   (`Manager::Collect_Keeping` without shared metadata).
//!
//! Schema index: `Budget`, `Build`, `Cache`, `Certificate`, `Check`, `Emit`,
//! `Execution`, `Fact`, `Package`, `Pipeline`, `Render`, `Report`, `Sample`,
//! `Savings`, `Scan`, `Selection`, `Side_Pass`, `Stage`, `Store` and
//! `Verification` declare one module per semantic leaf; each leaf is reached
//! path-qualified (`Stage::Row::Struct`, `Build::Fn`, `Store::Report::Read`,
//! ...).

pub mod Budget;

pub mod Build;

pub mod Cache;

pub mod Certificate;

pub mod Check;

pub mod Emit;

pub mod Execution;

pub mod Fact;

pub mod Package;

pub mod Pipeline;

pub mod Render;

pub mod Report;

pub mod Sample;

pub mod Savings;

pub mod Scan;

pub mod Selection;

pub mod Side_Pass;

pub mod Stage;

pub mod Store;

pub mod Verification;

#[cfg(test)]
mod Test;
