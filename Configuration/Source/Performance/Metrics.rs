//! # Performance::Metrics: one observability projection over existing cache, stage, fact-scan, selection and execution telemetry
//!
//! ## Contract
//!
//! - `Schema`: the unified metrics report schema tag
//!   (`land.performance.metrics/1`).
//! - `Sample`: the typed inputs read from existing owners, never a second
//!   telemetry source: `Stages` (`Hosted::Stage::Record` rows from stage trace
//!   JSONL), `Cache` (`Hosted::Cache::Metrics::Snapshot`, the one shared
//!   process-local cache and compaction counter set), `Shards`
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
//!   shared `Performance::Metrics::Documentation` process-local collector:
//!   Template index/card, Manual tree/page/icon and CoverageMatrix `--Fix`
//!   cache hit/miss/why/reused pages/cards), `Selection` (counts from
//!   `Validate::Select::Plan` through `Selection::From_Plan`/`For_Plan`/
//!   `For_Request`/`Full_With_Impact`, plus optional `Impact_Selection` closure
//!   counts through `Selection::With_Closure`), `Test` (`Test_Selection` from
//!   `Test::Impact::Plan`/`Summary`: selection vs executed/cached/failed,
//!   Full/Release flags, negative controls) and `Outcomes`
//!   (`Validate::Incremental::Outcomes` shared verification ledger rows) and
//!   `Pipeline` (`Pipeline_Row` from one `Build::Pipeline::Report`). `Package`
//!   is the shared `Performance::Metrics::Package` process-local collector
//!   (copy/stage cache hit/repair/miss/skip/uncached, why-rebuilt,
//!   Reused/Copied/Removed counts and bytes, copy/stage wall milliseconds);
//!   `Maintain.Package` and `Maintain.Package.Copy` Stage rows are folded into
//!   the same row only when no collector row is supplied, so process-local and
//!   trace-only reports never double count; the uncached
//!   `Maintain.Package.CachePrune` maintenance row stays its own Stage row.
//!   `Package_Prune` is the last completed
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
//! - `Build(&Sample) -> Report`: the one aggregation: per `(Stage, Owner)`
//!   cache hit/repair/miss/skip/uncached counts, why-rebuilt counts, wall/CPU/
//!   peak timings and hit/rebuild wall split; shared cache and compaction
//!   counters; fact scan counters (including per-file index hits/misses/
//!   updates, removals, renames and phase timings); Gate/Validate selection
//!   counts and outcome reuse; documentation cache hit/miss/why and
//!   reused/rendered pages/cards/icons (folding `Maintain.Documentation*` Stage
//!   rows into the same row); package copy/stage cache/reuse/copy/wall metrics
//!   and package prune/invalidation snapshot; execution lane snapshots; and
//!   build fan-out (`Stages`, `Owners`, `Runs`, `Failed`).
//! - `Render_JSON(&Report) -> String`: deterministic pretty JSON with trailing
//!   newline; `Render_JSONL(&Report) -> String`: one canonical JSON object per
//!   metric row (`kind`: `stage`, `why`, `pipeline-stage`, `cache`,
//!   `cache-layout`, `fact-scan`, `scan`, `side-pass`, `documentation`,
//!   `selection`, `verification`, `pipeline`, `test`, `package`,
//!   `package-prune`, `execution`, `fanout`) in deterministic order.
//!   `JSONL_Line(Kind, Value)` is the one JSONL row helper shared with
//!   `Build::Pipeline::Report::To_JSONL`.
//! - `Stage_Cache_Counts`, `Stage_Outcome_Row`, `Stage_Outcome_Savings`: the
//!   one stage cache-decision/savings aggregation owner. `Run_Savings`, the
//!   `Build::Pipeline::Report::Cache_Savings` per-run projection and
//!   `Pipeline_Savings::From_Rows` all derive from it;
//!   `Build::Pipeline::Report` remains the per-run stage-status owner
//!   (`ran`/`resumed`/`failed`/`detail`) and never re-implements the counts.
//! - `Pipeline_Row` / `Pipeline_Stage_Row` / `Pipeline_Savings`: the shared
//!   metrics projection of one `Build::Pipeline::Report` (selection, pass flag,
//!   summary, typed savings and per-stage status/cache/why/detail rows).
//!   `Pipeline_Row::From_Report` projects the report without recomputing
//!   statuses or savings and carries `Bypass` (full/release/forced runs);
//!   `Emit_Pipeline(Root, &Report)` stores the metrics report with that
//!   projection and the report's own `Verification_Prune`/`Impact` context in
//!   the existing `performance/metrics-report` slot and is best effort for
//!   pipeline callers.
//! - Release/bypass test selections clear the top-level `Verification_Prune`
//!   and `Package_Prune` snapshots in `Emit_Verification` (no verification
//!   maintenance or package-cache auto-prune ran) instead of carrying a
//!   previous process-wide `Last_Prune`; `Emit_Pipeline` also clears
//!   `Package_Prune` for a `Bypass` pipeline report. The stored Pipeline row
//!   and its own `Verification_Prune: None` are preserved. Callers without a
//!   `Test_Selection` (Gate under an active bypass scope or a CLI Test scenario
//!   Full/Release run) pass an explicit bypass flag through
//!   `Emit_Process_With_Bypass`/`Emit_Verification_With_Bypass`; the original
//!   `Emit_Process`/`Emit_Verification` signatures and all JSON/JSONL keys are
//!   unchanged.
//! - `Write_Report`/`Read_Report`/`Write_Baseline`/`Read_Baseline`: store the
//!   typed report in the existing `performance` stage-cache namespace
//!   (`metrics-report`, `metrics-baseline`) through `PerformanceCore::Store`;
//!   no JSON file, store kind or second cache is created.
//! - `Check(Root) -> Result<(), String>`: when both stored entries exist,
//!   evaluates the relative budgets in `Metrics::Budget` and fails only on
//!   `Regressed` rows; a missing report or baseline is no data, not a
//!   regression. Called by `Performance::Gate::Check` and `Performance
//!   --Check`.
//! - `Load_Traces(&[PathBuf]) -> Result<Vec<Hosted::Stage::Record>, String>`:
//!   reads existing stage trace JSONL files through
//!   `Hosted::Stage::Read_Trace`.
//! - `Pipeline_Savings` / `Stage_Outcome_Savings` / `Pipeline_Stage_Row` /
//!   `Pipeline_Row`: the one projection of a `Build::Pipeline::Report` into
//!   typed stage status/cache/why rows and savings
//!   (`Pipeline_Row::From_Report`) plus additive `Verification_Prune`/`Impact`
//!   and `Shard_Provenance`/`Certificate_Outcomes` context projected from the
//!   pipeline report; `Emit_Process` / `Emit_Verification` carry the stored
//!   `Pipeline` row from `Read_Report` when their sample has none, so a later
//!   verification/test emit never drops the pipeline rows written earlier in
//!   the same run; `Build::Pipeline::Report::Cache_Savings` and `To_JSONL`
//!   delegate here and to `JSONL_Line`, and `Emit_Pipeline(Root, &Report)`
//!   stores the pipeline row together with the process telemetry in
//!   `performance/metrics-report`.
//! - `Process_Sample` / `Emit_Process`: build a process-local sample from the
//!   stage ring, `Hosted::Cache::Metrics::Shared`,
//!   `Hosted::Scan::Metrics::Snapshot`,
//!   `Performance::Metrics::Documentation::Snapshot`, execution lanes and
//!   `Hosted::FactScan::Metrics::Shared().Snapshot()` when no explicit
//!   `Fact_Scan` statistics are supplied, plus
//!   `Performance::Metrics::Package::Snapshot()` and
//!   `Build::Package::Cache::Last_Prune()`; `Emit_Process` enriches the sample
//!   with `Validate::Incremental::Outcomes(Root)` and stores the report in the
//!   existing `performance/metrics-report` slot. `Verification_Sample` and
//!   `Emit_Verification` reuse `Process_Sample` plus test selection and
//!   parallel lane counts instead of a second sample builder.
//!   `Verification_Sample` / `Emit_Verification` add the shared
//!   `Validate::Incremental::Outcomes` ledger view, the `Test_Selection` counts
//!   and the parallel lane count.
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
//! - `Render_JSONL` emits both the nested `why` rows of a stage line and one
//!   flat `kind=why` line per `(Stage, Owner, Reason)` for direct filtering.
//! - `Cache_Layout` rows cover every `Hosted::Cache::Layout::All()` family at
//!   `Root`: presence and usage come from `Usage::Scan` and collection counts
//!   from `Metadata::Read`. Families whose collection is owner-specific and
//!   does not write the shared file-cache metadata report `Collects` and
//!   `Last_*` as zero while usage and presence stay accurate: the Fact redb
//!   store (GC/compaction/corruption live on `Fact_Scan` and `Cache.Shards`),
//!   the scanner cache (`Scan_Row`), and the Rest test-compile cache
//!   (`Manager::Collect_Keeping` without shared metadata).

/// Schema tag of one unified metrics report.
pub const Schema: &str = "land.performance.metrics/1";

pub use ::PerformanceDocumentation::{Merge_Why, Why_Row};

/// One `(Stage, Owner)` timing and cache outcome row.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Stage_Row {
	/// Canonical stage identifier.
	pub Stage: String,

	/// Source owner that implements the stage.
	pub Owner: String,

	/// Stage runs observed.
	pub Runs: u64,

	/// Runs whose cache outcome was `Hit`.
	pub Hits: u64,

	/// Runs whose cache outcome was `Repair`.
	pub Repairs: u64,

	/// Runs whose cache outcome was `Miss`.
	pub Misses: u64,

	/// Runs whose cache outcome was `Skip`.
	pub Skips: u64,

	/// Runs whose cache outcome was `Uncached`.
	pub Uncached: u64,

	/// Runs that did not complete successfully.
	pub Failed: u64,

	/// Runs that changed an output byte or derived row.
	pub Changed: u64,

	/// Sum of wall milliseconds over every run.
	pub Wall_Millis: u64,

	/// Maximum wall milliseconds of one run.
	pub Wall_Millis_Max: u64,

	/// Sum of reported CPU milliseconds over every run.
	pub CPU_Millis: u64,

	/// Maximum reported peak working set in bytes.
	pub Peak_Memory_Max: u64,

	/// Sum of wall milliseconds of runs whose cache outcome was `Hit`.
	pub Hit_Wall_Millis: u64,

	/// Sum of wall milliseconds of runs that were not `Hit` (rebuilt or ran
	/// uncached).
	pub Rebuild_Wall_Millis: u64,

	/// Why-rebuilt counts sorted by reason.
	pub Why: Vec<Why_Row>,
}

/// Cache-decision counts shared by every stage-savings projection (every count
/// is a ContainerCount; 1 stage run = 1 C).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stage_Cache_Counts {
	/// Stage runs whose cache outcome was `Hit`.
	pub Hits: ContainerCount,

	/// Stage runs whose cache outcome was `Repair`.
	pub Repairs: ContainerCount,

	/// Stage runs whose cache outcome was `Miss`.
	pub Misses: ContainerCount,

	/// Stage runs whose cache outcome was `Skip`.
	pub Skips: ContainerCount,

	/// Stage runs whose cache outcome was `Uncached`.
	pub Uncached: ContainerCount,

	/// Stage runs that did not complete successfully.
	pub Failed: ContainerCount,
}

impl Stage_Cache_Counts {
	/// Count one cache decision.
	pub fn Observe(&mut self, Cache: Hosted::Stage::Cache_Status) {
		match Cache {
			Hosted::Stage::Cache_Status::Hit => {
				self.Hits += ContainerCount::One()
			},

			Hosted::Stage::Cache_Status::Repair => {
				self.Repairs += ContainerCount::One()
			},

			Hosted::Stage::Cache_Status::Miss => {
				self.Misses += ContainerCount::One()
			},

			Hosted::Stage::Cache_Status::Skip => {
				self.Skips += ContainerCount::One()
			},

			Hosted::Stage::Cache_Status::Uncached => {
				self.Uncached += ContainerCount::One()
			},
		}
	}

	/// Add one aggregated stage row's counts.
	pub fn Add_Row(&mut self, Row: &Stage_Row) {
		self.Hits += ContainerCount::New(Row.Hits);

		self.Repairs += ContainerCount::New(Row.Repairs);

		self.Misses += ContainerCount::New(Row.Misses);

		self.Skips += ContainerCount::New(Row.Skips);

		self.Uncached += ContainerCount::New(Row.Uncached);

		self.Failed += ContainerCount::New(Row.Failed);
	}
}

/// One per-run pipeline stage outcome for the shared stage-savings projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stage_Outcome_Row {
	/// Cache decision of the stage probe, when one was made.
	pub Cache: Option<Hosted::Stage::Cache_Status>,

	/// Whether the stage body ran and succeeded.
	pub Ran: bool,

	/// Whether a current checkpoint resumed the stage.
	pub Resumed: bool,

	/// Whether the stage body failed.
	pub Failed: bool,
}

/// Typed per-run pipeline stage status and cache-decision savings: the one
/// aggregation behind `Stage_Outcome_Savings`, `Pipeline_Row` and
/// `Build::Pipeline::Report::Cache_Savings`.
#[derive(
	Clone,
	Copy,
	Debug,
	Default,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub struct Pipeline_Savings {
	pub Stages: u64,

	pub Ran: u64,

	pub Resumed: u64,

	pub Failed: u64,

	pub Hits: u64,

	pub Misses: u64,

	pub Repairs: u64,

	pub Skips: u64,

	pub Uncached: u64,
}

impl Pipeline_Savings {
	/// Fold one run's stage outcome rows into status and cache-decision counts.
	pub fn From_Rows(Rows: &[Stage_Outcome_Row]) -> Self {
		let mut Counts = Stage_Cache_Counts::default();

		let mut Stages = 0u64;

		let mut Ran = 0u64;

		let mut Resumed = 0u64;

		let mut Failed = 0u64;

		for Row in Rows {
			Stages += 1;

			if let Some(Cache) = Row.Cache {
				Counts.Observe(Cache);
			}

			if Row.Ran {
				Ran += 1;
			}

			if Row.Resumed {
				Resumed += 1;
			}

			if Row.Failed {
				Failed += 1;
			}
		}

		Pipeline_Savings {
			Stages,

			Ran,

			Resumed,

			Failed,

			Hits: Counts.Hits.Value(),

			Misses: Counts.Misses.Value(),

			Repairs: Counts.Repairs.Value(),

			Skips: Counts.Skips.Value(),

			Uncached: Counts.Uncached.Value(),
		}
	}
}

/// Per-run stage status and cache-decision savings for pipeline reports: the
/// one aggregation behind `Build::Pipeline::Report::Cache_Savings`.
pub fn Stage_Outcome_Savings(Rows: &[Stage_Outcome_Row]) -> serde_json::Value {
	serde_json::to_value(Pipeline_Savings::From_Rows(Rows))
		.unwrap_or(serde_json::Value::Null)
}

/// One `Build::Pipeline` stage outcome row for the shared metrics report:
/// semantic stage id/label, status, checkpoint cache/why decision, change flag
/// and detail (the resume/skip reason).
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Pipeline_Stage_Row {
	/// Semantic stage id (`Build::Pipeline::Stage::ID()`).
	pub Stage: String,

	/// Human stage label.
	pub Label: String,

	/// `ran`, `resumed` or `failed`.
	pub Status: String,

	/// Checkpoint cache decision when the stage was probed.
	pub Cache: Option<String>,

	/// Checkpoint rebuild reason when the stage was probed.
	pub Why: Option<String>,

	/// Whether the stage body changed anything.
	pub Changed: bool,

	/// Stage detail or checkpoint note (the resume/skip reason).
	pub Detail: String,
}

/// One `Build::Pipeline` DAG/checkpoint report projection: selection, pass
/// flag, summary, typed savings and per-stage status rows.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Pipeline_Row {
	/// Selection label when the run came from a named CLI surface.
	pub Selection: Option<String>,

	/// Whether every selected stage passed.
	pub Passed: bool,

	/// Whether the run bypassed every checkpoint and nested verification cache
	/// (`Build::Pipeline::Report::Bypass`, full/release/forced runs).
	#[serde(default)]
	pub Bypass: bool,

	/// Verification-ledger prune summary projected from
	/// `Build::Pipeline::Report::Verification_Prune`, when maintenance ran in
	/// this run.
	#[serde(default)]
	pub Verification_Prune: Option<crate::Validate::Incremental::Prune_Report>,

	/// Impact closure counts projected from `Build::Pipeline::Report::Impact`,
	/// when the run carried selection context. This is pipeline run context;
	/// the unified `Selection.Impact` row remains owned by the caller's
	/// `Validate::Select` plan and is never fabricated from this field (so
	/// `selection.impact-*` budgets stay `None` for a trace-only pipeline
	/// emit, while `Pipeline_Row.Impact` carries the closure counts).
	#[serde(default)]
	pub Impact: Option<Impact_Selection>,

	/// Additive `shard_provenance` snapshot projected from
	/// `Build::Pipeline::Report::Shard_Provenance`; absent/null remains null.
	#[serde(default)]
	pub Shard_Provenance: Option<serde_json::Value>,

	/// Additive `certificate_outcomes` snapshot projected from
	/// `Build::Pipeline::Report::Certificate_Outcomes`; absent/null remains
	/// null.
	#[serde(default)]
	pub Certificate_Outcomes: Option<serde_json::Value>,

	/// One-line outcome summary.
	pub Summary: String,

	/// Status and cache-decision savings over this run.
	pub Savings: Pipeline_Savings,

	/// Per-stage outcomes in execution order.
	pub Stages: Vec<Pipeline_Stage_Row>,
}

impl Pipeline_Row {
	/// Project one shared `Build::Pipeline::Report` into metrics rows without
	/// recomputing stage statuses or savings.
	pub fn From_Report(Report: &crate::Build::Pipeline::Report) -> Self {
		let Rows: Vec<Stage_Outcome_Row> = Report
			.Stages
			.iter()
			.map(|Each| {
				Stage_Outcome_Row {
					Cache: Each.Cache,

					Ran: Each.Status == crate::Build::Pipeline::Status::Ran,

					Resumed: Each.Status
						== crate::Build::Pipeline::Status::Resumed,

					Failed: Each.Status
						== crate::Build::Pipeline::Status::Failed,
				}
			})
			.collect();

		Pipeline_Row {
			Selection: Report.Selection.map(|Each| Each.Label().to_string()),

			Passed: Report.Passed,

			Bypass: Report.Bypass,

			Verification_Prune: Report.Verification_Prune.clone(),

			Impact: Report.Impact.as_ref().map(Impact_Selection::From_Closure),

			Shard_Provenance: Report.Shard_Provenance.clone(),

			Certificate_Outcomes: Report.Certificate_Outcomes.clone(),

			Summary: Report.Summary(),

			Savings: Pipeline_Savings::From_Rows(&Rows),

			Stages: Report
				.Stages
				.iter()
				.map(|Each| {
					Pipeline_Stage_Row {
						Stage: Each.Stage.ID().to_string(),

						Label: Each.Stage.Label().to_string(),

						Status: Each.Status.Label().to_string(),

						Cache: Each
							.Cache
							.map(|Value| Value.As_Str().to_string()),

						Why: Each.Why.map(|Value| Value.As_Str().to_string()),

						Changed: Each.Changed,

						Detail: Each.Detail.clone(),
					}
				})
				.collect(),
		}
	}
}

/// Shared process-local cache and compaction decision counters from
/// `Hosted::Cache::Metrics` (the one counter set every cache consumer records).
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Cache_Row {
	pub Hits: u64,

	pub Misses: u64,

	pub Repairs: u64,

	pub Skips: u64,

	pub Writes: u64,

	pub Evicted: u64,

	pub Expired: u64,

	pub Corrupt: u64,

	pub Corrupt_Removed: u64,

	pub Temps: u64,

	pub Objects: u64,

	pub Leased_Refused: u64,

	pub Locked_Refused: u64,

	pub Pruned: u64,

	pub Compaction_Evaluations: u64,

	pub Compactions: u64,

	pub Compaction_No_Progress: u64,

	pub Compaction_Skipped: u64,

	pub Compaction_Failed: u64,

	pub Compaction_Reclaimed_Bytes: u64,

	pub Compaction_Last_Reclaimable_Bytes: u64,

	pub Compaction_Last_Reclaimed_Bytes: u64,

	#[serde(default)]
	pub Garbage_Removed: u64,

	#[serde(default)]
	pub Garbage_Errors: u64,

	#[serde(default)]
	pub Migration_Migrated: u64,

	#[serde(default)]
	pub Migration_Kept: u64,

	#[serde(default)]
	pub Migration_Undecodable: u64,

	#[serde(default)]
	pub Migration_Rolled_Back: u64,

	#[serde(default)]
	pub Migration_Index_Repaired: u64,

	#[serde(default)]
	pub Migration_Index_Removed: u64,

	#[serde(default)]
	pub Migration_Manifest_Repaired: u64,

	#[serde(default)]
	pub Corruption_Isolated: u64,

	/// Per-shard fact-cache compaction/GC/migration rows, sorted by label.
	#[serde(default)]
	pub Shards: Vec<Cache_Shard_Row>,
}

/// One shared cache family's on-disk layout, size accounting and last
/// collection summary from `Hosted::Cache::{Layout, Usage, Metadata}`.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Cache_Layout_Row {
	/// Family directory name (`Layout::Kind::Directory`).
	pub Kind: String,

	/// Fixed manager namespace when the family owns one.
	pub Namespace: Option<String>,

	/// Environment prefix for family limits when it owns one.
	pub Limits_Prefix: Option<String>,

	/// Whether the family directory or metadata exists on disk.
	pub Present: bool,

	pub Entries: u64,

	pub Entry_Bytes: u64,

	pub Objects: u64,

	pub Object_Bytes: u64,

	pub Trees: u64,

	pub Tree_Bytes: u64,

	pub Leases: u64,

	pub Lease_Bytes: u64,

	pub Other: u64,

	pub Other_Bytes: u64,

	pub Total_Files: u64,

	pub Total_Bytes: u64,

	/// Recorded collection passes from the shared metadata summary.
	pub Collects: u64,

	/// Last collection timestamp in Unix milliseconds.
	pub Updated: u64,

	pub Last_Evicted: u64,

	pub Last_Expired: u64,

	pub Last_Corrupt_Removed: u64,

	pub Last_Temps_Removed: u64,

	pub Last_Objects_Removed: u64,
}

/// One shard's fact-cache compaction, garbage-collection and migration counters
/// from `Hosted::Cache::Metrics::Shard_Snapshot`.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Cache_Shard_Row {
	pub Label: String,

	pub Compaction_Evaluations: u64,

	pub Compactions: u64,

	pub Compaction_No_Progress: u64,

	pub Compaction_Skipped: u64,

	pub Compaction_Failed: u64,

	pub Compaction_Reclaimed_Bytes: u64,

	pub Compaction_Last_Reclaimable_Bytes: u64,

	pub Compaction_Last_Reclaimed_Bytes: u64,

	pub Garbage_Removed: u64,

	pub Garbage_Errors: u64,

	pub Migration_Migrated: u64,

	pub Migration_Kept: u64,

	pub Migration_Undecodable: u64,

	pub Migration_Rolled_Back: u64,

	pub Migration_Index_Repaired: u64,

	pub Migration_Index_Removed: u64,

	pub Migration_Manifest_Repaired: u64,

	pub Corruption_Isolated: u64,
}

/// Shared scanner cache decision counters from
/// `Hosted::Scan::Metrics::Snapshot`.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Scan_Row {
	pub File_Hits: u64,

	pub File_Misses: u64,

	pub Text_Hits: u64,

	pub Text_Misses: u64,

	pub Parsed_Hits: u64,

	pub Parsed_Misses: u64,

	pub Parsed_Persisted_Hits: u64,

	pub Parsed_Persisted_Misses: u64,

	pub Parsed_Writes: u64,

	pub Parsed_Errors: u64,

	pub Directory_Hits: u64,

	pub Directory_Misses: u64,

	pub Directory_Persisted_Hits: u64,

	pub Directory_Persisted_Misses: u64,

	pub Directory_Writes: u64,

	pub Directory_Errors: u64,

	#[serde(default)]
	pub Gc_Runs: u64,

	#[serde(default)]
	pub Gc_Removed: u64,

	#[serde(default)]
	pub Gc_Kept: u64,

	#[serde(default)]
	pub Gc_Errors: u64,
}

/// Fact scan counters and phase timings from `Hosted::FactScan::Stats::Struct`.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Fact_Row {
	pub Files: usize,

	pub Scanned: usize,

	pub Skipped: usize,

	pub Cached: usize,

	pub Parsed: usize,

	pub Symbols_Cached: usize,

	pub Symbols_Parsed: usize,

	pub Bytes_Read: u64,

	pub Bytes_Cached: u64,

	pub Cache_Writes: usize,

	pub Cache_Errors: usize,

	pub Pruned: usize,

	pub Index_Hits: usize,

	pub Index_Misses: usize,

	pub Index_Updates: usize,

	pub Manifest_Writes: usize,

	pub Removed: usize,

	pub Renamed: usize,

	pub Garbage_Collected: usize,

	pub Cache_Enabled: bool,

	pub Cache_Read_Only: bool,

	pub Threads: usize,

	pub Read_Ms: u64,

	pub Symbols_Ms: u64,

	pub Collect_Ms: u64,

	pub Merge_Ms: u64,
}

/// Impact closure counts projected from `Validate::Impact::Closure` (every
/// count is a ContainerCount; 1 entry = 1 C).
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Impact_Selection {
	/// Impact closure mode label (`full`, `selected`, `fallback`,
	/// `unchanged`).
	pub Mode: String,

	/// Whether the selection owner fell back to the full matrix.
	pub Full_Fallback: bool,

	pub Owners: ContainerCount,

	pub Fact_Families: ContainerCount,

	pub Producers: ContainerCount,

	pub Artifacts: ContainerCount,

	pub Stages: ContainerCount,

	pub Shards: ContainerCount,

	pub Cross_Owner: ContainerCount,

	pub Cross_Shard: ContainerCount,

	pub Reasons: ContainerCount,

	/// Sum of every closure count except `Reasons`.
	pub Total: ContainerCount,
}

impl Impact_Selection {
	/// Project the counts of one Impact closure.
	pub fn From_Closure(Closure: &crate::Validate::Impact::Closure) -> Self {
		let Owners = ContainerCount::New(Closure.Owners.len() as u64);

		let Fact_Families =
			ContainerCount::New(Closure.Fact_Families.len() as u64);

		let Producers = ContainerCount::New(Closure.Producers.len() as u64);

		let Artifacts = ContainerCount::New(Closure.Artifacts.len() as u64);

		let Stages = ContainerCount::New(Closure.Stages.len() as u64);

		let Shards = ContainerCount::New(Closure.Shards.len() as u64);

		let Cross_Owner = ContainerCount::New(Closure.Cross_Owner.len() as u64);

		let Cross_Shard = ContainerCount::New(Closure.Cross_Shard.len() as u64);

		let Reasons = ContainerCount::New(Closure.Reasons.len() as u64);

		let Total = Owners
			+ Fact_Families
			+ Producers
			+ Artifacts
			+ Stages
			+ Shards
			+ Cross_Owner
			+ Cross_Shard;

		Impact_Selection {
			Mode: Closure.Mode.Label().to_string(),

			Full_Fallback: Closure.Full_Fallback,

			Owners,

			Fact_Families,

			Producers,

			Artifacts,

			Stages,

			Shards,

			Cross_Owner,

			Cross_Shard,

			Reasons,

			Total,
		}
	}
}

/// Gate/Validate selection counts projected from `Validate::Select::Plan`.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Selection {
	/// Selection mode label (`full`, `selected`, `fallback`, `unchanged`).
	pub Mode: String,

	/// Changed files the plan is based on.
	pub Changed_Files: usize,

	pub Selected_Rows: usize,

	pub Selected_Generators: usize,

	pub Selected_Validators: usize,

	pub Selected_Gates: usize,

	pub Selected_Unit_Tests: usize,

	pub Selected_Vitest_Tests: usize,

	pub Selected_Scenarios: usize,

	pub Selected_Probes: usize,

	pub Selected_Shards: usize,

	/// Sum of every selected column.
	pub Selected_Total: usize,

	/// Impact closure counts, when the caller supplied the closure.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Impact: Option<Impact_Selection>,
}

impl Selection {
	/// Project the selected columns of one change-impact plan.
	pub fn From_Plan(Plan: &crate::Validate::Select::Plan) -> Self {
		let Selected_Rows = Plan.Rows.len();

		let Selected_Generators = Plan.Generators.len();

		let Selected_Validators = Plan.Validators.len();

		let Selected_Gates = Plan.Gates.len();

		let Selected_Unit_Tests = Plan.Unit_Tests.len();

		let Selected_Vitest_Tests = Plan.Vitest_Tests.len();

		let Selected_Scenarios = Plan.Scenarios.len();

		let Selected_Probes = Plan.Probes.len();

		let Selected_Shards = Plan.Shards.len();

		let Selected_Total = Selected_Rows
			+ Selected_Generators
			+ Selected_Validators
			+ Selected_Gates
			+ Selected_Unit_Tests
			+ Selected_Vitest_Tests
			+ Selected_Scenarios
			+ Selected_Probes
			+ Selected_Shards;

		Selection {
			Mode: Plan.Mode.Label().to_string(),

			Changed_Files: Plan.Changed.len(),

			Selected_Rows,

			Selected_Generators,

			Selected_Validators,

			Selected_Gates,

			Selected_Unit_Tests,

			Selected_Vitest_Tests,

			Selected_Scenarios,

			Selected_Probes,

			Selected_Shards,

			Selected_Total,

			Impact: None,
		}
	}

	/// Attach the Impact closure counts to this selection projection.
	pub fn With_Closure(
		mut self,

		Closure: &crate::Validate::Impact::Closure,
	) -> Self {
		self.Impact = Some(Impact_Selection::From_Closure(Closure));

		self
	}

	/// Project the selected columns and the Impact closure counts together.
	pub fn From_Plan_With_Closure(
		Plan: &crate::Validate::Select::Plan,

		Closure: &crate::Validate::Impact::Closure,
	) -> Self {
		Self::From_Plan(Plan).With_Closure(Closure)
	}

	/// Project one explicit Select request and its Impact closure counts;
	/// `None` when the Impact query cannot be built.
	pub fn For_Request(
		Root: &std::path::Path,

		Request: &crate::Validate::Select::Request,
	) -> Option<Self> {
		let Query =
			crate::Validate::Impact::Query_Request(Root, Request).ok()?;

		Some(Self::From_Plan_With_Closure(&Query.Plan, &Query.Closure()))
	}

	/// Project one Select plan and its Impact closure counts; falls back to
	/// plain Select counts when the closure cannot be built.
	pub fn For_Plan(
		Root: &std::path::Path,

		Plan: &crate::Validate::Select::Plan,
	) -> Self {
		match crate::Validate::Impact::Query_Plan(Root, Plan) {
			Ok(Query) => Self::From_Plan_With_Closure(Plan, &Query.Closure()),

			Err(_) => Self::From_Plan(Plan),
		}
	}

	/// Project the full default Select request (no selection flags) and its
	/// Impact closure counts; `None` when the Impact query cannot be built.
	pub fn Full_With_Impact(Root: &std::path::Path) -> Option<Self> {
		Self::For_Request(Root, &crate::Validate::Select::Request::default())
	}
}

/// Gate/Validate selection savings and outcome-cache reuse.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Selection_Row {
	/// Plan selection counts.
	pub Selection: Selection,

	/// Runs of `Maintain.Gate*`/`Maintain.Validate*` stages observed in the
	/// trace.
	pub Outcome_Runs: u64,

	/// Those runs served by a recorded passing outcome (`Cache_Status::Hit`).
	pub Outcome_Hits: u64,

	/// Those runs that executed their body (`Outcome_Runs - Outcome_Hits`).
	pub Outcome_Executed: u64,
}

/// Test selection and execution counts projected from `Test::Impact::Plan`
/// and `Test::Impact::Summary`.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Test_Selection {
	/// Test-impact plan mode (`full`, `selected`, `unchanged`).
	pub Mode: String,

	/// Whether the plan selected the complete suite.
	pub Full: bool,

	/// Whether the caller declared a release run (complete suite, no cache).
	pub Release: bool,

	/// Changed files the plan is based on.
	pub Changed_Files: usize,

	/// Unmapped changed files that forced the full fallback.
	pub Unmapped_Files: usize,

	/// Selected suites in the plan.
	pub Selected_Suites: usize,

	pub Rust_Suites: usize,

	pub Vitest_Suites: usize,

	pub TypeScript_Suites: usize,

	pub Negative_Controls: usize,

	/// Suites executed (passed + failed); cached hits are not executed.
	pub Executed: u64,

	pub Passed: u64,

	pub Cached: u64,

	pub Failed: u64,
}

impl Test_Selection {
	/// Project the selection counts of one test-impact plan.
	pub fn From_Plan(Plan: &crate::Test::Impact::Plan) -> Self {
		let Rust_Suites = Plan
			.Suites
			.iter()
			.filter(|Each| Each.Kind == crate::Test::Impact::Kind::Rust)
			.count();

		let Vitest_Suites = Plan
			.Suites
			.iter()
			.filter(|Each| Each.Kind == crate::Test::Impact::Kind::Vitest)
			.count();

		let TypeScript_Suites = Plan
			.Suites
			.iter()
			.filter(|Each| Each.Kind == crate::Test::Impact::Kind::TypeScript)
			.count();

		let Negative_Controls =
			Plan.Suites.iter().filter(|Each| Each.Negative_Controls).count();

		Test_Selection {
			Mode: Plan.Mode.Label().to_string(),

			Full: Plan.Mode == crate::Test::Impact::Mode::Full,

			Release: false,

			Changed_Files: Plan.Changed.len(),

			Unmapped_Files: Plan.Unmapped.len(),

			Selected_Suites: Plan.Suites.len(),

			Rust_Suites,

			Vitest_Suites,

			TypeScript_Suites,

			Negative_Controls,

			..Test_Selection::default()
		}
	}

	/// Mark a release run (complete suite, never narrowed and never cached).
	pub fn With_Release(mut self, Release: bool) -> Self {
		self.Release = Release;

		self.Full = self.Full || Release;

		self
	}

	/// Project the execution counts of one test-impact summary.
	pub fn With_Summary(
		mut self,
		Summary: &crate::Test::Impact::Summary,
	) -> Self {
		self.Executed = (Summary.Passed + Summary.Failed) as u64;

		self.Passed = Summary.Passed as u64;

		self.Cached = Summary.Cached as u64;

		self.Failed = Summary.Failed as u64;

		self
	}
}

/// One stage's shared verification outcome counts for cache savings
/// projections.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Outcome_Stage_Row {
	pub Stage: String,

	pub Total: u64,

	pub Hits: u64,

	pub Misses: u64,

	pub Passed: u64,
}

/// One Store::Shard's Merkle root row.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Shard_Root_Row {
	/// Canonical `Store::Shard` name.
	pub Shard: String,

	/// Per-shard Merkle root over the shard's sorted member leaves.
	pub Root: String,
}

/// One shard's provenance verification counts from the
/// `Maintain.Provenance.Shard.<Shard>` stage rows plus its Merkle root.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Shard_Provenance_Row {
	/// Canonical `Store::Shard` name.
	pub Shard: String,

	/// Per-shard Merkle root, empty when no roots were supplied.
	pub Root: String,

	/// Verification runs observed for the shard.
	pub Runs: u64,

	/// Runs served by a recorded passing shard outcome.
	pub Hits: u64,

	/// Runs that missed and recomputed the shard body.
	pub Misses: u64,

	/// Runs executed uncached (full/release/recheck).
	pub Uncached: u64,

	/// Runs whose shard verification failed.
	pub Failed: u64,

	/// Runs that recomputed the shard body (`Runs - Hits`).
	pub Recomputed: u64,

	/// Sum of wall milliseconds over every shard run.
	pub Wall_Millis: u64,
}

/// One certificate outcome cache row from the shared verification ledger view.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Certificate_Outcome_Row {
	/// Certificate path (slot name).
	pub Name: String,

	/// Current probe cache decision (`hit`, `miss`, `uncached`, ...).
	pub Cache: String,

	/// Current probe rebuild reason.
	pub Why: String,

	/// Whether the recorded outcome is current and reusable.
	pub Passed: bool,

	/// Input digest of the recorded certificate outcome identity.
	pub Input_Digest: String,

	/// Output digest of the recorded certificate outcome.
	pub Output_Digest: String,
}

/// Test and verification outcome metrics over stage telemetry, the shared
/// `Validate::Incremental` ledger view and the test selection summary.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Verification_Row {
	/// Test selection vs execution counts, when a test plan was supplied.
	pub Test: Option<Test_Selection>,

	/// Test suite stage runs (`Maintain.Test`) observed in the trace.
	pub Test_Runs: u64,

	pub Test_Hits: u64,

	pub Test_Misses: u64,

	pub Test_Skips: u64,

	pub Test_Uncached: u64,

	pub Test_Failed: u64,

	pub Test_Changed: u64,

	pub Test_Wall_Millis: u64,

	pub Test_Hit_Wall_Millis: u64,

	pub Test_Rebuild_Wall_Millis: u64,

	pub Test_Why: Vec<Why_Row>,

	/// Test suite runs executed by the shard-parallel runner.
	pub Shard_Runs: u64,

	pub Shard_Failed: u64,

	pub Shard_Wall_Millis: u64,

	/// Scenario runner runs (`Maintain.Test` with the Scenario Cache owner).
	pub Scenario_Runs: u64,

	pub Scenario_Hits: u64,

	pub Scenario_Misses: u64,

	pub Scenario_Uncached: u64,

	pub Scenario_Failed: u64,

	pub Scenario_Wall_Millis: u64,

	pub Scenario_Rebuild_Wall_Millis: u64,

	/// Parallel shard lanes the caller reported for this run.
	pub Parallel_Lanes: u64,

	/// Shared verification ledger pass/report outcomes by stage family.
	pub Outcomes_Total: u64,

	pub Outcomes_Validate: u64,

	pub Outcomes_Gate: u64,

	pub Outcomes_Test: u64,

	pub Outcomes_Scenario: u64,

	pub Outcomes_Other: u64,

	/// Outcome cache decisions and pass/fail counts over the ledger rows.
	pub Outcomes_Hits: u64,

	pub Outcomes_Misses: u64,

	pub Outcomes_Repairs: u64,

	pub Outcomes_Skips: u64,

	pub Outcomes_Uncached: u64,

	pub Outcomes_Passed: u64,

	pub Outcomes_Failed: u64,

	/// Per-stage outcome counts sorted by stage for savings projections.
	pub Outcome_Stages: Vec<Outcome_Stage_Row>,

	/// Per-shard Store::Shard Merkle roots, in `Store::Shard::All` order.
	#[serde(default)]
	pub Shard_Roots: Vec<Shard_Root_Row>,

	/// Whole-store shard Merkle root, empty when no roots were supplied.
	#[serde(default)]
	pub Shard_Root_All: String,

	/// Per-shard provenance verification rows (roots plus
	/// `Maintain.Provenance.Shard.<Shard>` stage counts).
	#[serde(default)]
	pub Shard_Provenance: Vec<Shard_Provenance_Row>,

	/// Totals over `Shard_Provenance`.
	#[serde(default)]
	pub Shard_Provenance_Runs: u64,

	#[serde(default)]
	pub Shard_Provenance_Hits: u64,

	#[serde(default)]
	pub Shard_Provenance_Misses: u64,

	#[serde(default)]
	pub Shard_Provenance_Recomputed: u64,

	#[serde(default)]
	pub Shard_Provenance_Failed: u64,

	#[serde(default)]
	pub Shard_Provenance_Wall_Millis: u64,

	/// Process-local certificate outcome cache event counts, when observed.
	#[serde(default)]
	pub Certificate: Option<Certificate::Row>,

	/// Certificate outcome cache rows from the shared verification ledger
	/// (`Maintain.Validate.Certificate`).
	#[serde(default)]
	pub Certificate_Outcomes: Vec<Certificate_Outcome_Row>,

	/// Counts over `Certificate_Outcomes` current probe state.
	#[serde(default)]
	pub Certificate_Outcome_Hits: u64,

	#[serde(default)]
	pub Certificate_Outcome_Misses: u64,

	#[serde(default)]
	pub Certificate_Outcome_Passed: u64,

	#[serde(default)]
	pub Certificate_Outcome_Failed: u64,
}

/// One execution lane snapshot from `Hosted::Execution::Metrics`.
#[derive(
	Clone,
	Copy,
	Debug,
	Default,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Lane_Row {
	pub Capacity: usize,

	pub Active: usize,

	pub Waiting: usize,

	pub Submitted: u64,

	pub Completed: u64,

	pub Panicked: u64,

	pub Dropped: u64,

	pub Rejected: u64,

	pub Blocking: u64,
}

/// Execution lane metrics from `Hosted::Execution::Metrics::Snapshot`.
#[derive(
	Clone,
	Copy,
	Debug,
	Default,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Execution_Row {
	pub Interactive: Lane_Row,

	pub Normal: Lane_Row,

	pub Background: Lane_Row,

	pub Tracked: usize,

	pub Direct: u64,
}

/// Build fan-out summary over the observed stage rows.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Fanout_Row {
	/// Distinct stage identifiers observed.
	pub Stages: usize,

	/// Distinct source owners observed.
	pub Owners: usize,

	/// Total stage runs observed.
	pub Runs: u64,

	/// Stage runs that did not complete successfully.
	pub Failed: u64,
}

/// The unified `land.performance.metrics/1` report.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Report {
	/// Report schema tag (`Schema`).
	pub Schema: String,

	/// Per-`(Stage, Owner)` rows sorted by stage then owner.
	pub Stages: Vec<Stage_Row>,

	/// Shared cache and compaction counter snapshot, when observed in this
	/// process.
	pub Cache: Option<Cache_Row>,

	/// Per-family shared cache layout, size accounting and last collection
	/// rows.
	#[serde(default)]
	pub Cache_Layout: Vec<Cache_Layout_Row>,

	/// Fact scan statistics, when supplied by the scan owner.
	pub Fact_Scan: Option<Fact_Row>,

	/// Rest Fact side-pass cache summary, when recorded in this process.
	#[serde(default)]
	pub Side_Pass: Option<Side_Pass::Row>,

	/// Shared scanner cache counters, when observed in this process.
	pub Scan: Option<Scan_Row>,

	/// Documentation cache hit/miss/why and reused pages/cards, when observed.
	pub Documentation: Option<Documentation::Row>,

	/// Package copy/stage cache, reuse, copy and wall metrics, when observed.
	#[serde(default)]
	pub Package: Option<Package::Row>,

	/// Last completed package cache prune/invalidation snapshot, when
	/// observed.
	#[serde(default)]
	pub Package_Prune: Option<crate::Build::Package::Cache::Prune_Report>,

	/// Gate/Validate selection and outcome reuse, when supplied.
	pub Selection: Option<Selection_Row>,

	/// Test and verification outcome metrics, when supplied or observed.
	pub Verification: Option<Verification_Row>,

	/// Last completed verification-ledger prune/invalidation snapshot, when
	/// observed.
	#[serde(default)]
	pub Verification_Prune: Option<crate::Validate::Incremental::Prune_Report>,

	/// Shared `Build::Pipeline` DAG/checkpoint outcome projection, when a
	/// pipeline run was supplied.
	#[serde(default)]
	pub Pipeline: Option<Pipeline_Row>,

	/// Execution lane snapshot, when observed in this process.
	pub Execution: Option<Execution_Row>,

	/// Build fan-out summary (always present; zero without stage records).
	pub Fanout: Fanout_Row,
}

/// Typed inputs read from existing owners for one metrics report.
#[derive(Clone, Debug, Default)]
pub struct Sample {
	pub Stages: Vec<Hosted::Stage::Record>,

	pub Cache: Option<Hosted::Cache::Metrics::Snapshot>,

	/// Per-family cache layout rows measured from the shared cache root at
	/// `Root`.
	pub Cache_Layout: Vec<Cache_Layout_Row>,

	/// Per-shard fact-cache metrics observed in this process; absent in
	/// explicit test samples so their rows stay empty and deterministic.
	pub Shards: Option<Vec<Hosted::Cache::Metrics::Shard_Snapshot>>,

	pub Fact_Scan: Option<Hosted::FactScan::Stats::FactScanStatsRow>,

	/// Rest Fact side-pass cache metrics from the shared process-local holder.
	pub Side_Pass:
		Option<Rest::CLI::Run::Inspect::Fact::SidePassCache::Summary>,

	pub Scan: Option<Hosted::Scan::Metrics::Snapshot>,

	/// Documentation cache metrics from the shared process-local collector.
	pub Documentation: Option<Documentation::Row>,

	/// Package copy/stage metrics from the shared process-local collector.
	pub Package: Option<Package::Row>,

	/// Last completed package cache prune/invalidation snapshot.
	pub Package_Prune: Option<crate::Build::Package::Cache::Prune_Report>,

	pub Execution: Option<Hosted::Execution::Metrics::Snapshot>,

	pub Selection: Option<Selection>,

	/// Test selection/execution counts from `Test::Impact`.
	pub Test: Option<Test_Selection>,

	/// Shared verification ledger rows from `Validate::Incremental::Outcomes`.
	pub Outcomes: Vec<crate::Validate::Incremental::Outcome_Row>,

	/// Last completed verification-ledger prune/invalidation snapshot.
	pub Verification_Prune: Option<crate::Validate::Incremental::Prune_Report>,

	/// Parallel shard lanes used by the test run, when known.
	pub Parallel_Lanes: Option<usize>,

	/// Shared `Build::Pipeline` DAG/checkpoint outcome projection, when
	/// supplied.
	pub Pipeline: Option<Pipeline_Row>,

	/// Per-shard Store::Shard Merkle roots at `Root`, when known.
	pub Shard_Roots: Vec<(String, String)>,

	/// Whole-store shard Merkle root at `Root`, when known.
	pub Shard_Root_All: String,

	/// Certificate outcome cache collector row from the shared process-local
	/// collector.
	pub Certificate: Option<Certificate::Row>,
}

#[derive(Default)]
struct Stage_Accumulator {
	Runs: u64,

	Counts: Stage_Cache_Counts,

	Changed: u64,

	Wall_Millis: u64,

	Wall_Millis_Max: u64,

	CPU_Millis: u64,

	Peak_Memory_Max: u64,

	Hit_Wall_Millis: u64,

	Rebuild_Wall_Millis: u64,

	Why: BBTreeMap<String, u64>,
}

/// Aggregate one sample into the unified metrics report.
pub fn Build(Sample: &Sample) -> Report {
	let mut By_Stage: BBTreeMap<(String, String), Stage_Accumulator> =
		BBTreeMap::new();

	for Record in &Sample.Stages {
		let Entry = By_Stage
			.entry((Record.Stage.clone(), Record.Owner.clone()))
			.or_default();

		Entry.Runs += 1;

		Entry.Counts.Observe(Record.Cache);

		if !Record.Success {
			Entry.Counts.Failed += ContainerCount::One();
		}

		if Record.Changed {
			Entry.Changed += 1;
		}

		Entry.Wall_Millis += Record.Wall_Millis;

		Entry.Wall_Millis_Max = Entry.Wall_Millis_Max.max(Record.Wall_Millis);

		Entry.CPU_Millis += Record.CPU_Millis.unwrap_or(0);

		Entry.Peak_Memory_Max =
			Entry.Peak_Memory_Max.max(Record.Peak_Memory_Bytes.unwrap_or(0));

		match Record.Cache {
			Hosted::Stage::Cache_Status::Hit => {
				Entry.Hit_Wall_Millis += Record.Wall_Millis;
			},

			_ => Entry.Rebuild_Wall_Millis += Record.Wall_Millis,
		}

		*Entry
			.Why
			.entry(Record.Why_Rebuilt.As_Str().to_string())
			.or_insert(0) += 1;
	}

	let mut Stages: Vec<Stage_Row> = Vec::new();

	let mut Stage_Set: BBTreeSet<String> = BBTreeSet::new();

	let mut Owner_Set: BBTreeSet<String> = BBTreeSet::new();

	let mut Runs = 0u64;

	let mut Failed = 0u64;

	for ((Stage, Owner), Each) in &By_Stage {
		Stage_Set.insert(Stage.clone());

		Owner_Set.insert(Owner.clone());

		Runs += Each.Runs;

		Failed += Each.Counts.Failed.Value();

		let Why: Vec<Why_Row> = Each
			.Why
			.iter()
			.map(|(Reason, Count)| {
				Why_Row { Reason: Reason.clone(), Count: *Count }
			})
			.collect();

		Stages.push(Stage_Row {
			Stage: Stage.clone(),

			Owner: Owner.clone(),

			Runs: Each.Runs,

			Hits: Each.Counts.Hits.Value(),

			Repairs: Each.Counts.Repairs.Value(),

			Misses: Each.Counts.Misses.Value(),

			Skips: Each.Counts.Skips.Value(),

			Uncached: Each.Counts.Uncached.Value(),

			Failed: Each.Counts.Failed.Value(),

			Changed: Each.Changed,

			Wall_Millis: Each.Wall_Millis,

			Wall_Millis_Max: Each.Wall_Millis_Max,

			CPU_Millis: Each.CPU_Millis,

			Peak_Memory_Max: Each.Peak_Memory_Max,

			Hit_Wall_Millis: Each.Hit_Wall_Millis,

			Rebuild_Wall_Millis: Each.Rebuild_Wall_Millis,

			Why,
		});
	}

	Stages.sort_by(|Left, Right| {
		(&Left.Stage, &Left.Owner).cmp(&(&Right.Stage, &Right.Owner))
	});

	let Outcome_Runs: u64 = Stages
		.iter()
		.filter(|Each| {
			Each.Stage.starts_with("Maintain.Gate")
				|| Each.Stage.starts_with("Maintain.Validate")
				|| Each.Stage.starts_with("Maintain.Test")
		})
		.map(|Each| Each.Runs)
		.sum();

	let Outcome_Hits: u64 = Stages
		.iter()
		.filter(|Each| {
			Each.Stage.starts_with("Maintain.Gate")
				|| Each.Stage.starts_with("Maintain.Validate")
				|| Each.Stage.starts_with("Maintain.Test")
		})
		.map(|Each| Each.Hits)
		.sum();

	let Selection = Sample.Selection.as_ref().map(|Each| {
		Selection_Row {
			Selection: Each.clone(),

			Outcome_Runs,

			Outcome_Hits,

			Outcome_Executed: Outcome_Runs.saturating_sub(Outcome_Hits),
		}
	});

	let Test_Rows: Vec<&Stage_Row> = Stages
		.iter()
		.filter(|Each| {
			Each.Stage == "Maintain.Test"
				&& !Each.Owner.ends_with("/Scenario/Source/Cache.rs")
		})
		.collect();

	let Scenario_Rows: Vec<&Stage_Row> = Stages
		.iter()
		.filter(|Each| {
			Each.Stage == "Maintain.Test"
				&& Each.Owner.ends_with("/Scenario/Source/Cache.rs")
		})
		.collect();

	let Shard_Rows: Vec<&Stage_Row> = Test_Rows
		.iter()
		.copied()
		.filter(|Each| Each.Owner.ends_with("/Test/Shard.rs"))
		.collect();

	let Test_Runs: u64 = Test_Rows.iter().map(|Each| Each.Runs).sum();

	let Test_Hits: u64 = Test_Rows.iter().map(|Each| Each.Hits).sum();

	let Test_Misses: u64 = Test_Rows.iter().map(|Each| Each.Misses).sum();

	let Test_Skips: u64 = Test_Rows.iter().map(|Each| Each.Skips).sum();

	let Test_Uncached: u64 = Test_Rows.iter().map(|Each| Each.Uncached).sum();

	let Test_Failed: u64 = Test_Rows.iter().map(|Each| Each.Failed).sum();

	let Test_Changed: u64 = Test_Rows.iter().map(|Each| Each.Changed).sum();

	let Test_Wall_Millis: u64 =
		Test_Rows.iter().map(|Each| Each.Wall_Millis).sum();

	let Test_Hit_Wall_Millis: u64 =
		Test_Rows.iter().map(|Each| Each.Hit_Wall_Millis).sum();

	let Test_Rebuild_Wall_Millis: u64 =
		Test_Rows.iter().map(|Each| Each.Rebuild_Wall_Millis).sum();

	let mut Test_Why_Map: BBTreeMap<String, u64> = BBTreeMap::new();

	for Row in &Test_Rows {
		for Why in &Row.Why {
			*Test_Why_Map.entry(Why.Reason.clone()).or_insert(0) += Why.Count;
		}
	}

	let Test_Why: Vec<Why_Row> = Test_Why_Map
		.iter()
		.map(|(Reason, Count)| {
			Why_Row { Reason: Reason.clone(), Count: *Count }
		})
		.collect();

	let Shard_Runs: u64 = Shard_Rows.iter().map(|Each| Each.Runs).sum();

	let Shard_Failed: u64 = Shard_Rows.iter().map(|Each| Each.Failed).sum();

	let Shard_Wall_Millis: u64 =
		Shard_Rows.iter().map(|Each| Each.Wall_Millis).sum();

	let Scenario_Runs: u64 = Scenario_Rows.iter().map(|Each| Each.Runs).sum();

	let Scenario_Hits: u64 = Scenario_Rows.iter().map(|Each| Each.Hits).sum();

	let Scenario_Misses: u64 =
		Scenario_Rows.iter().map(|Each| Each.Misses).sum();

	let Scenario_Uncached: u64 =
		Scenario_Rows.iter().map(|Each| Each.Uncached).sum();

	let Scenario_Failed: u64 =
		Scenario_Rows.iter().map(|Each| Each.Failed).sum();

	let Scenario_Wall_Millis: u64 =
		Scenario_Rows.iter().map(|Each| Each.Wall_Millis).sum();

	let Scenario_Rebuild_Wall_Millis: u64 =
		Scenario_Rows.iter().map(|Each| Each.Rebuild_Wall_Millis).sum();

	let Outcomes_Total = Sample.Outcomes.len() as u64;

	let Outcomes_Validate = Sample
		.Outcomes
		.iter()
		.filter(|Each| Each.Stage.starts_with("Maintain.Validate"))
		.count() as u64;

	let Outcomes_Gate = Sample
		.Outcomes
		.iter()
		.filter(|Each| Each.Stage.starts_with("Maintain.Gate"))
		.count() as u64;

	let Outcomes_Test = Sample
		.Outcomes
		.iter()
		.filter(|Each| {
			Each.Stage.starts_with("Maintain.Test")
				&& !Each.Name.starts_with("scenario:")
		})
		.count() as u64;

	let Outcomes_Scenario = Sample
		.Outcomes
		.iter()
		.filter(|Each| {
			Each.Stage.starts_with("Maintain.Test")
				&& Each.Name.starts_with("scenario:")
		})
		.count() as u64;

	let Outcomes_Other = Outcomes_Total.saturating_sub(
		Outcomes_Validate + Outcomes_Gate + Outcomes_Test + Outcomes_Scenario,
	);

	let mut Outcomes_Hits = 0u64;

	let mut Outcomes_Misses = 0u64;

	let mut Outcomes_Repairs = 0u64;

	let mut Outcomes_Skips = 0u64;

	let mut Outcomes_Uncached = 0u64;

	let mut Outcomes_Passed = 0u64;

	let mut Outcomes_Failed = 0u64;

	let mut Outcome_By_Stage: BBTreeMap<String, (u64, u64, u64, u64)> =
		BBTreeMap::new();

	for Row in &Sample.Outcomes {
		let Entry =
			Outcome_By_Stage.entry(Row.Stage.clone()).or_insert((0, 0, 0, 0));

		Entry.0 += 1;

		match Row.Cache {
			Hosted::Stage::Cache_Status::Hit => {
				Outcomes_Hits += 1;

				Entry.1 += 1;
			},

			Hosted::Stage::Cache_Status::Repair => Outcomes_Repairs += 1,

			Hosted::Stage::Cache_Status::Miss => {
				Outcomes_Misses += 1;

				Entry.2 += 1;
			},

			Hosted::Stage::Cache_Status::Skip => Outcomes_Skips += 1,

			Hosted::Stage::Cache_Status::Uncached => Outcomes_Uncached += 1,
		}

		if Row.Passed {
			Outcomes_Passed += 1;

			Entry.3 += 1;
		} else {
			Outcomes_Failed += 1;
		}
	}

	let Outcome_Stages: Vec<Outcome_Stage_Row> = Outcome_By_Stage
		.iter()
		.map(|(Stage, (Total, Hits, Misses, Passed))| {
			Outcome_Stage_Row {
				Stage: Stage.clone(),

				Total: *Total,

				Hits: *Hits,

				Misses: *Misses,

				Passed: *Passed,
			}
		})
		.collect();

	let Shard_Roots: Vec<Shard_Root_Row> = Sample
		.Shard_Roots
		.iter()
		.map(|(Shard, Root)| {
			Shard_Root_Row { Shard: Shard.clone(), Root: Root.clone() }
		})
		.collect();

	let Shard_Root_All = match Sample.Shard_Root_All.is_empty() {
		true => {
			match Shard_Roots.is_empty() {
				true => String::new(),

				false => {
					let Pairs: Vec<(String, String)> = Shard_Roots
						.iter()
						.map(|Each| (Each.Shard.clone(), Each.Root.clone()))
						.collect();

					Store::Shard::Merkle::Root_All_From_Roots(&Pairs)
				},
			}
		},

		false => Sample.Shard_Root_All.clone(),
	};

	let mut Shard_Provenance_Map: BBTreeMap<
		String,
		(u64, u64, u64, u64, u64, u64),
	> = BBTreeMap::new();

	for Stage in Stages
		.iter()
		.filter(|Each| Each.Stage.starts_with("Maintain.Provenance.Shard."))
	{
		let Shard =
			Stage.Stage["Maintain.Provenance.Shard.".len()..].to_string();

		if Shard.is_empty() {
			continue;
		}

		let Entry =
			Shard_Provenance_Map.entry(Shard).or_insert((0, 0, 0, 0, 0, 0));

		Entry.0 += Stage.Runs;

		Entry.1 += Stage.Hits;

		Entry.2 += Stage.Misses;

		Entry.3 += Stage.Uncached;

		Entry.4 += Stage.Failed;

		Entry.5 += Stage.Wall_Millis;
	}

	let mut Shard_Provenance: Vec<Shard_Provenance_Row> = Vec::new();

	let mut Emitted_Shards: BBTreeSet<String> = BBTreeSet::new();

	for Root_Row in &Shard_Roots {
		Emitted_Shards.insert(Root_Row.Shard.clone());

		let Counts = Shard_Provenance_Map
			.get(&Root_Row.Shard)
			.copied()
			.unwrap_or((0, 0, 0, 0, 0, 0));

		let (Runs, Hits, Misses, Uncached, Failed, Wall_Millis) = Counts;

		Shard_Provenance.push(Shard_Provenance_Row {
			Shard: Root_Row.Shard.clone(),

			Root: Root_Row.Root.clone(),

			Runs,

			Hits,

			Misses,

			Uncached,

			Failed,

			Recomputed: Runs.saturating_sub(Hits),

			Wall_Millis,
		});
	}

	for (Shard, (Runs, Hits, Misses, Uncached, Failed, Wall_Millis)) in
		&Shard_Provenance_Map
	{
		if Emitted_Shards.contains(Shard) {
			continue;
		}

		Shard_Provenance.push(Shard_Provenance_Row {
			Shard: Shard.clone(),

			Root: String::new(),

			Runs: *Runs,

			Hits: *Hits,

			Misses: *Misses,

			Uncached: *Uncached,

			Failed: *Failed,

			Recomputed: Runs.saturating_sub(*Hits),

			Wall_Millis: *Wall_Millis,
		});
	}

	let Shard_Provenance_Runs: u64 =
		Shard_Provenance.iter().map(|Each| Each.Runs).sum();

	let Shard_Provenance_Hits: u64 =
		Shard_Provenance.iter().map(|Each| Each.Hits).sum();

	let Shard_Provenance_Misses: u64 =
		Shard_Provenance.iter().map(|Each| Each.Misses).sum();

	let Shard_Provenance_Recomputed: u64 =
		Shard_Provenance.iter().map(|Each| Each.Recomputed).sum();

	let Shard_Provenance_Failed: u64 =
		Shard_Provenance.iter().map(|Each| Each.Failed).sum();

	let Shard_Provenance_Wall_Millis: u64 =
		Shard_Provenance.iter().map(|Each| Each.Wall_Millis).sum();

	let Certificate_Outcomes: Vec<Certificate_Outcome_Row> = Sample
		.Outcomes
		.iter()
		.filter(|Each| Each.Stage == crate::Validate::Certificate::Stage)
		.map(|Each| {
			Certificate_Outcome_Row {
				Name: Each.Name.clone(),

				Cache: Each.Cache.As_Str().to_string(),

				Why: Each.Why.As_Str().to_string(),

				Passed: Each.Passed,

				Input_Digest: Each.Input_Digest.clone(),

				Output_Digest: Each.Output_Digest.clone(),
			}
		})
		.collect();

	let Certificate_Outcome_Hits: u64 = Certificate_Outcomes
		.iter()
		.filter(|Each| Each.Cache == Hosted::Stage::Cache_Status::Hit.As_Str())
		.count() as u64;

	let Certificate_Outcome_Misses: u64 = Certificate_Outcomes
		.iter()
		.filter(|Each| Each.Cache == Hosted::Stage::Cache_Status::Miss.As_Str())
		.count() as u64;

	let Certificate_Outcome_Passed: u64 =
		Certificate_Outcomes.iter().filter(|Each| Each.Passed).count() as u64;

	let Certificate_Outcome_Failed: u64 =
		Certificate_Outcomes.len() as u64 - Certificate_Outcome_Passed;

	let Verification = match Sample.Test.is_some()
		|| Outcomes_Total > 0
		|| Test_Runs > 0
		|| Scenario_Runs > 0
		|| Sample.Parallel_Lanes.is_some()
		|| !Shard_Roots.is_empty()
		|| !Shard_Provenance.is_empty()
		|| Sample.Certificate.is_some()
		|| !Certificate_Outcomes.is_empty()
	{
		true => {
			Some(Verification_Row {
				Test: Sample.Test.clone(),

				Test_Runs,

				Test_Hits,

				Test_Misses,

				Test_Skips,

				Test_Uncached,

				Test_Failed,

				Test_Changed,

				Test_Wall_Millis,

				Test_Hit_Wall_Millis,

				Test_Rebuild_Wall_Millis,

				Test_Why,

				Shard_Runs,

				Shard_Failed,

				Shard_Wall_Millis,

				Scenario_Runs,

				Scenario_Hits,

				Scenario_Misses,

				Scenario_Uncached,

				Scenario_Failed,

				Scenario_Wall_Millis,

				Scenario_Rebuild_Wall_Millis,

				Parallel_Lanes: Sample.Parallel_Lanes.unwrap_or(0) as u64,

				Outcomes_Total,

				Outcomes_Validate,

				Outcomes_Gate,

				Outcomes_Test,

				Outcomes_Scenario,

				Outcomes_Other,

				Outcomes_Hits,

				Outcomes_Misses,

				Outcomes_Repairs,

				Outcomes_Skips,

				Outcomes_Uncached,

				Outcomes_Passed,

				Outcomes_Failed,

				Outcome_Stages,

				Shard_Roots,

				Shard_Root_All,

				Shard_Provenance,

				Shard_Provenance_Runs,

				Shard_Provenance_Hits,

				Shard_Provenance_Misses,

				Shard_Provenance_Recomputed,

				Shard_Provenance_Failed,

				Shard_Provenance_Wall_Millis,

				Certificate: Sample.Certificate.clone(),

				Certificate_Outcomes,

				Certificate_Outcome_Hits,

				Certificate_Outcome_Misses,

				Certificate_Outcome_Passed,

				Certificate_Outcome_Failed,
			})
		},

		false => None,
	};

	let Documentation = {
		let mut Row = Sample.Documentation.clone();

		for Stage in Stages
			.iter()
			.filter(|Each| Each.Stage.starts_with("Maintain.Documentation"))
		{
			let Target = Row.get_or_insert_with(Default::default);

			if Stage.Stage == "Maintain.Documentation.Gc" {
				Target.Documentation_Gc_Runs += Stage.Runs;
			} else if Stage.Stage == "Maintain.Documentation.Gc.Pruned" {
				Target.Documentation_Gc_Pruned += Stage.Runs;
			} else if Stage.Stage == "Maintain.Documentation.Publish.Gc.Pruned"
			{
				Target.Publish_Gc_Pruned += Stage.Runs;
			} else if Stage.Stage.starts_with("Maintain.Documentation.Publish")
			{
				Target.Publish_Hits += Stage.Hits;

				Target.Publish_Misses += Stage.Misses;

				Target.Publish_Repairs += Stage.Repairs;

				if Stage.Failed == 0 {
					Target.Publish_Verified += Stage.Runs;
				} else {
					Target.Publish_Failures += Stage.Failed;
				}
			} else {
				Target.Documentation_Hits += Stage.Hits;

				Target.Documentation_Misses += Stage.Misses;

				Target.Documentation_Repairs += Stage.Repairs;

				Target.Documentation_Uncached += Stage.Uncached;

				Target.Documentation_Changed += Stage.Changed;

				Target.Documentation_Failures += Stage.Failed;
			}

			Target.Uncached += Stage.Uncached;

			Target.Changed += Stage.Changed;

			Target.Merge_Why(&Stage.Why);
		}

		Row
	};

	let Package = match Sample.Package.clone() {
		Some(Row) => Some(Row),

		None => {
			let mut Row = Package::Row::default();

			for Stage in Stages.iter().filter(|Each| {
				Each.Stage == "Maintain.Package"
					|| Each.Stage == "Maintain.Package.Copy"
			}) {
				let Copy = Stage.Stage == "Maintain.Package.Copy";

				Row.Fold_Stage_Row(Copy, Stage);
			}

			match Row.Is_Empty() {
				true => None,

				false => Some(Row),
			}
		},
	};

	Report {
		Schema: String::from(Schema),

		Stages,

		Cache_Layout: Sample.Cache_Layout.clone(),

		Cache: Sample.Cache.as_ref().map(|Snapshot| {
			let mut Row = Cache_Row::from(Snapshot);

			Row.Shards = Sample
				.Shards
				.as_deref()
				.unwrap_or(&[])
				.iter()
				.map(Cache_Shard_Row::from)
				.collect();

			Row
		}),

		Fact_Scan: Sample.Fact_Scan.as_ref().map(Fact_Row::from),

		Side_Pass: Sample.Side_Pass.as_ref().map(Side_Pass::Row::from),

		Scan: Sample.Scan.as_ref().map(Scan_Row::from),

		Documentation,

		Package,

		Package_Prune: Sample.Package_Prune.clone(),

		Selection,

		Verification,

		Verification_Prune: Sample.Verification_Prune.clone(),

		Pipeline: Sample.Pipeline.clone(),

		Execution: Sample.Execution.as_ref().map(Execution_Row::from),

		Fanout: Fanout_Row {
			Stages: Stage_Set.len(),

			Owners: Owner_Set.len(),

			Runs,

			Failed,
		},
	}
}

impl From<&Hosted::Cache::Metrics::Snapshot> for Cache_Row {
	fn from(Value: &Hosted::Cache::Metrics::Snapshot) -> Self {
		Cache_Row {
			Hits: Value.Hits,

			Misses: Value.Misses,

			Repairs: Value.Repairs,

			Skips: Value.Skips,

			Writes: Value.Writes,

			Evicted: Value.Evicted,

			Expired: Value.Expired,

			Corrupt: Value.Corrupt,

			Corrupt_Removed: Value.Corrupt_Removed,

			Temps: Value.Temps,

			Objects: Value.Objects,

			Leased_Refused: Value.Leased_Refused,

			Locked_Refused: Value.Locked_Refused,

			Pruned: Value.Pruned,

			Compaction_Evaluations: Value.Compaction_Evaluations,

			Compactions: Value.Compactions,

			Compaction_No_Progress: Value.Compaction_No_Progress,

			Compaction_Skipped: Value.Compaction_Skipped,

			Compaction_Failed: Value.Compaction_Failed,

			Compaction_Reclaimed_Bytes: Value.Compaction_Reclaimed_Bytes,

			Compaction_Last_Reclaimable_Bytes: Value
				.Compaction_Last_Reclaimable_Bytes,

			Compaction_Last_Reclaimed_Bytes: Value
				.Compaction_Last_Reclaimed_Bytes,

			Garbage_Removed: Value.Garbage_Removed,

			Garbage_Errors: Value.Garbage_Errors,

			Migration_Migrated: Value.Migration_Migrated,

			Migration_Kept: Value.Migration_Kept,

			Migration_Undecodable: Value.Migration_Undecodable,

			Migration_Rolled_Back: Value.Migration_Rolled_Back,

			Migration_Index_Repaired: Value.Migration_Index_Repaired,

			Migration_Index_Removed: Value.Migration_Index_Removed,

			Migration_Manifest_Repaired: Value.Migration_Manifest_Repaired,

			Corruption_Isolated: Value.Corruption_Isolated,

			Shards: Vec::new(),
		}
	}
}

impl From<&Hosted::Cache::Metrics::Shard_Snapshot> for Cache_Shard_Row {
	fn from(Value: &Hosted::Cache::Metrics::Shard_Snapshot) -> Self {
		Cache_Shard_Row {
			Label: Value.Label.clone(),

			Compaction_Evaluations: Value.Compaction_Evaluations,

			Compactions: Value.Compactions,

			Compaction_No_Progress: Value.Compaction_No_Progress,

			Compaction_Skipped: Value.Compaction_Skipped,

			Compaction_Failed: Value.Compaction_Failed,

			Compaction_Reclaimed_Bytes: Value.Compaction_Reclaimed_Bytes,

			Compaction_Last_Reclaimable_Bytes: Value
				.Compaction_Last_Reclaimable_Bytes,

			Compaction_Last_Reclaimed_Bytes: Value
				.Compaction_Last_Reclaimed_Bytes,

			Garbage_Removed: Value.Garbage_Removed,

			Garbage_Errors: Value.Garbage_Errors,

			Migration_Migrated: Value.Migration_Migrated,

			Migration_Kept: Value.Migration_Kept,

			Migration_Undecodable: Value.Migration_Undecodable,

			Migration_Rolled_Back: Value.Migration_Rolled_Back,

			Migration_Index_Repaired: Value.Migration_Index_Repaired,

			Migration_Index_Removed: Value.Migration_Index_Removed,

			Migration_Manifest_Repaired: Value.Migration_Manifest_Repaired,

			Corruption_Isolated: Value.Corruption_Isolated,
		}
	}
}

impl From<&Hosted::Scan::Metrics::Snapshot> for Scan_Row {
	fn from(Value: &Hosted::Scan::Metrics::Snapshot) -> Self {
		Scan_Row {
			File_Hits: Value.File_Hits,

			File_Misses: Value.File_Misses,

			Text_Hits: Value.Text_Hits,

			Text_Misses: Value.Text_Misses,

			Parsed_Hits: Value.Parsed_Hits,

			Parsed_Misses: Value.Parsed_Misses,

			Parsed_Persisted_Hits: Value.Parsed_Persisted_Hits,

			Parsed_Persisted_Misses: Value.Parsed_Persisted_Misses,

			Parsed_Writes: Value.Parsed_Writes,

			Parsed_Errors: Value.Parsed_Errors,

			Directory_Hits: Value.Directory_Hits,

			Directory_Misses: Value.Directory_Misses,

			Directory_Persisted_Hits: Value.Directory_Persisted_Hits,

			Directory_Persisted_Misses: Value.Directory_Persisted_Misses,

			Directory_Writes: Value.Directory_Writes,

			Directory_Errors: Value.Directory_Errors,

			Gc_Runs: Value.Gc_Runs,

			Gc_Removed: Value.Gc_Removed,

			Gc_Kept: Value.Gc_Kept,

			Gc_Errors: Value.Gc_Errors,
		}
	}
}

impl From<&Hosted::FactScan::Stats::FactScanStatsRow> for Fact_Row {
	fn from(Value: &Hosted::FactScan::Stats::FactScanStatsRow) -> Self {
		Fact_Row {
			Files: Value.Files,

			Scanned: Value.Scanned,

			Skipped: Value.Skipped,

			Cached: Value.Cached,

			Parsed: Value.Parsed,

			Symbols_Cached: Value.Symbols_Cached,

			Symbols_Parsed: Value.Symbols_Parsed,

			Bytes_Read: Value.Bytes_Read,

			Bytes_Cached: Value.Bytes_Cached,

			Cache_Writes: Value.Cache_Writes,

			Cache_Errors: Value.Cache_Errors,

			Pruned: Value.Pruned,

			Index_Hits: Value.Index_Hits,

			Index_Misses: Value.Index_Misses,

			Index_Updates: Value.Index_Updates,

			Manifest_Writes: Value.Manifest_Writes,

			Removed: Value.Removed,

			Renamed: Value.Renamed,

			Garbage_Collected: Value.Garbage_Collected,

			Cache_Enabled: Value.Cache_Enabled,

			Cache_Read_Only: Value.Cache_Read_Only,

			Threads: Value.Threads,

			Read_Ms: Value.Read_Ms.min(u64::MAX as u128) as u64,

			Symbols_Ms: Value.Symbols_Ms.min(u64::MAX as u128) as u64,

			Collect_Ms: Value.Collect_Ms.min(u64::MAX as u128) as u64,

			Merge_Ms: Value.Merge_Ms.min(u64::MAX as u128) as u64,
		}
	}
}

impl From<&Hosted::Execution::Metrics::LaneSnapshot> for Lane_Row {
	fn from(Value: &Hosted::Execution::Metrics::LaneSnapshot) -> Self {
		Lane_Row {
			Capacity: Value.Capacity,

			Active: Value.Active,

			Waiting: Value.Waiting,

			Submitted: Value.Submitted,

			Completed: Value.Completed,

			Panicked: Value.Panicked,

			Dropped: Value.Dropped,

			Rejected: Value.Rejected,

			Blocking: Value.Blocking,
		}
	}
}

impl From<&Hosted::Execution::Metrics::Snapshot> for Execution_Row {
	fn from(Value: &Hosted::Execution::Metrics::Snapshot) -> Self {
		Execution_Row {
			Interactive: Lane_Row::from(&Value.Interactive),

			Normal: Lane_Row::from(&Value.Normal),

			Background: Lane_Row::from(&Value.Background),

			Tracked: Value.Tracked,

			Direct: Value.Direct,
		}
	}
}

/// Read existing stage trace JSONL files through `Hosted::Stage::Read_Trace`.
pub fn Load_Traces(
	Paths: &[std::path::PathBuf],
) -> Result<Vec<Hosted::Stage::Record>, String> {
	let mut Out: Vec<Hosted::Stage::Record> = Vec::new();

	for Path in Paths {
		Out.extend(Hosted::Stage::Read_Trace(Path)?);
	}

	Ok(Out)
}

/// Build a process-local sample from the stage ring, shared cache and execution
/// counters.
pub fn Process_Sample(
	Selection: Option<Selection>,

	Fact_Scan: Option<Hosted::FactScan::Stats::FactScanStatsRow>,
) -> Sample {
	let Fact_Scan =
		Fact_Scan.or_else(|| Hosted::FactScan::Metrics::Shared().Snapshot());

	Sample {
		Stages: Hosted::Stage::Read(),

		Cache: Some(Hosted::Cache::Metrics::Shared().Snapshot()),

		Cache_Layout: Vec::new(),

		Shards: Some(Hosted::Cache::Metrics::Shards()),

		Fact_Scan,

		Side_Pass: Rest::CLI::Run::Inspect::Fact::SidePassCache::Shared()
			.Snapshot(),

		Scan: Some(Hosted::Scan::Metrics::Snapshot()),

		Documentation: Documentation::Snapshot(),

		Package: Package::Snapshot(),

		Package_Prune: crate::Build::Package::Cache::Last_Prune(),

		Execution: Some(Hosted::Execution::Global::Fn().Metrics()),

		Selection,

		Test: None,

		Outcomes: Vec::new(),

		Verification_Prune: crate::Validate::Incremental::Last_Prune(),

		Parallel_Lanes: None,

		Pipeline: None,

		Shard_Roots: Vec::new(),

		Shard_Root_All: String::new(),

		Certificate: Certificate::Snapshot(),
	}
}

/// Carry the last stored `Build::Pipeline` projection into a metrics sample
/// that does not supply one, so verification/test/gate emitters never drop the
/// pipeline rows written by `Emit_Pipeline` earlier in the same run (for
/// example a watch cycle runs stages before emitting verification/test
/// metrics). One stored report slot; no second cache or table.
fn Preserve_Pipeline(Root: &std::path::Path, mut Sample: Sample) -> Sample {
	if Sample.Pipeline.is_none() {
		if let Ok(Some(Existing)) = Read_Report(Root) {
			Sample.Pipeline = Existing.Pipeline;
		}
	}

	Sample
}

/// Measure every shared cache family's layout, usage and metadata at `Root`.
pub fn Cache_Layout_Rows(Root: &std::path::Path) -> Vec<Cache_Layout_Row> {
	Hosted::Cache::Layout::All()
		.iter()
		.map(|Kind| {
			let Directory = Hosted::Cache::Layout::Directory(Root, *Kind);

			let Usage = Hosted::Cache::Usage::Scan(&Directory);

			let Metadata = Hosted::Cache::Metadata::Read(&Directory);

			Cache_Layout_Row {
				Kind: Kind.Directory().to_string(),

				Namespace: Kind.Namespace().map(str::to_string),

				Limits_Prefix: Kind.Limits_Prefix().map(str::to_string),

				Present: Directory.is_dir() || Metadata.is_some(),

				Entries: Usage.Entries,

				Entry_Bytes: Usage.Entry_Bytes,

				Objects: Usage.Objects,

				Object_Bytes: Usage.Object_Bytes,

				Trees: Usage.Trees,

				Tree_Bytes: Usage.Tree_Bytes,

				Leases: Usage.Leases,

				Lease_Bytes: Usage.Lease_Bytes,

				Other: Usage.Other,

				Other_Bytes: Usage.Other_Bytes,

				Total_Files: Usage.Total_Files,

				Total_Bytes: Usage.Total_Bytes,

				Collects: Metadata
					.as_ref()
					.map(|Each| Each.Collects)
					.unwrap_or(0),

				Updated: Metadata
					.as_ref()
					.map(|Each| Each.Updated)
					.unwrap_or(0),

				Last_Evicted: Metadata
					.as_ref()
					.map(|Each| Each.Last_Evicted)
					.unwrap_or(0),

				Last_Expired: Metadata
					.as_ref()
					.map(|Each| Each.Last_Expired)
					.unwrap_or(0),

				Last_Corrupt_Removed: Metadata
					.as_ref()
					.map(|Each| Each.Last_Corrupt_Removed)
					.unwrap_or(0),

				Last_Temps_Removed: Metadata
					.as_ref()
					.map(|Each| Each.Last_Temps_Removed)
					.unwrap_or(0),

				Last_Objects_Removed: Metadata
					.as_ref()
					.map(|Each| Each.Last_Objects_Removed)
					.unwrap_or(0),
			}
		})
		.collect()
}

/// Attach the shared cache layout rows at `Root` to one sample.
fn Bind_Cache_Layout(Root: &std::path::Path, mut Sample: Sample) -> Sample {
	Sample.Cache_Layout = Cache_Layout_Rows(Root);

	Sample
}

/// Attach the current per-shard Store::Shard Merkle roots to one sample.
fn Bind_Shard_Provenance(Root: &std::path::Path, mut Sample: Sample) -> Sample {
	if let Ok((Roots, Root_All)) = crate::Provenance::Shard::Snapshot(Root) {
		Sample.Shard_Roots = Roots;

		Sample.Shard_Root_All = Root_All;
	}

	Sample
}

/// Clear verification and package prune snapshots for an explicit
/// Full/Release bypass emit that has no `Test_Selection` to carry the Release
/// flag (for example Gate::Fn under an active bypass scope or a CLI Test
/// scenario run). Bypass runs perform no verification/package prune, so a
/// previous process-wide `Last_Prune` must not be projected as this run's
/// outcome; the stored Pipeline row is preserved by `Preserve_Pipeline`.
fn Clear_Bypass_Prune(Sample: &mut Sample) {
	Sample.Verification_Prune = None;

	Sample.Package_Prune = None;
}

/// Build and store the unified metrics report from in-process telemetry.
///
/// Best effort for stage owners: the caller ignores the error so metrics never
/// fail a build, gate or regeneration.
pub fn Emit_Process(
	Root: &std::path::Path,

	Selection: Option<Selection>,

	Fact_Scan: Option<Hosted::FactScan::Stats::FactScanStatsRow>,
) -> Result<Report, String> {
	Emit_Process_With_Bypass(Root, Selection, Fact_Scan, false)
}

/// `Emit_Process` with an explicit Full/Release bypass flag: when `Bypass` is
/// true, verification and package prune snapshots are cleared from the sample
/// instead of projecting stale process-wide `Last_Prune` values (no prune ran).
pub fn Emit_Process_With_Bypass(
	Root: &std::path::Path,

	Selection: Option<Selection>,

	Fact_Scan: Option<Hosted::FactScan::Stats::FactScanStatsRow>,

	Bypass: bool,
) -> Result<Report, String> {
	let mut Sample =
		Preserve_Pipeline(Root, Process_Sample(Selection, Fact_Scan));

	Sample = Bind_Cache_Layout(Root, Sample);

	Sample = Bind_Shard_Provenance(Root, Sample);

	Sample.Outcomes = crate::Validate::Incremental::Outcomes(Root);

	if Bypass {
		Clear_Bypass_Prune(&mut Sample);
	}

	let Report = Build(&Sample);

	Write_Report(Root, &Report)?;

	Ok(Report)
}

/// Build and store the unified metrics report from in-process telemetry plus
/// one shared `Build::Pipeline::Report` projection; best effort for stage
/// owners (an emit failure never fails or alters the pipeline report). A
/// bypass pipeline report (`Pipeline.Bypass`) clears verification/package
/// prune snapshots in both the top-level report and `Pipeline_Row`, so a
/// caller-supplied prune can never project as a bypass run's outcome.
pub fn Emit_Pipeline(
	Root: &std::path::Path,

	Pipeline: &crate::Build::Pipeline::Report,
) -> Result<Report, String> {
	let mut Sample = Bind_Shard_Provenance(
		Root,
		Bind_Cache_Layout(Root, Process_Sample(None, None)),
	);

	Sample.Outcomes = crate::Validate::Incremental::Outcomes(Root);

	// The pipeline report owns this run's prune/impact context: use it rather
	// than a previous process-wide Last_Prune snapshot so full/release bypass
	// and deferred-maintenance runs report no prune for this run consistently
	// in both the top-level metrics row and Pipeline_Row.
	let mut Row = Pipeline_Row::From_Report(Pipeline);

	if Pipeline.Bypass {
		// Bypass (Full/Release/forced) runs never prune: clear any
		// caller-supplied prune snapshot in both projections so a bypass report
		// can never present a stale or foreign prune as this run's outcome.
		Sample.Verification_Prune = None;

		Sample.Package_Prune = None;

		Row.Verification_Prune = None;
	} else {
		Sample.Verification_Prune = Pipeline.Verification_Prune.clone();
	}

	Sample.Pipeline = Some(Row);

	let Report = Build(&Sample);

	Write_Report(Root, &Report)?;

	Ok(Report)
}

/// Build a verification sample from the process stage ring, shared cache and
/// execution counters plus the shared verification ledger view at `Root`.
pub fn Verification_Sample(
	Root: &std::path::Path,

	Selection: Option<Selection>,

	Test: Option<Test_Selection>,

	Parallel_Lanes: Option<usize>,
) -> Sample {
	let mut Sample = Process_Sample(Selection, None);

	Sample = Bind_Cache_Layout(Root, Sample);

	Sample = Bind_Shard_Provenance(Root, Sample);

	Sample.Test = Test;

	Sample.Outcomes = crate::Validate::Incremental::Outcomes(Root);

	Sample.Parallel_Lanes = Parallel_Lanes;

	Sample
}

/// Clear the process-wide `Last_Prune` snapshots for a release/full test
/// selection: Full and Release plans skip verification maintenance and
/// package-cache auto-prune (`Test::Cache::Maintain` returns early on
/// `Mode::Full`), so the metrics report must not present a prior cycle's prune
/// as this run's outcome. The stored Pipeline row (with its own
/// `Verification_Prune: None` for bypass cycles) is preserved by
/// `Preserve_Pipeline`.
fn Clear_Release_Prune(Sample: &mut Sample) {
	if Sample.Test.as_ref().is_some_and(|Each| Each.Release || Each.Full) {
		Sample.Verification_Prune = None;

		Sample.Package_Prune = None;
	}
}

/// Build and store the unified metrics report from in-process telemetry plus
/// the shared verification ledger; best effort for stage owners.
pub fn Emit_Verification(
	Root: &std::path::Path,

	Selection: Option<Selection>,

	Test: Option<Test_Selection>,

	Parallel_Lanes: Option<usize>,
) -> Result<Report, String> {
	Emit_Verification_With_Bypass(Root, Selection, Test, Parallel_Lanes, false)
}

/// `Emit_Verification` with an explicit Full/Release bypass flag for callers
/// that have no `Test_Selection` to carry the Release flag (CLI Test scenario
/// runs). Bypass clears verification/package prune snapshots from the sample;
/// process-wide `Last_Prune` snapshots are not mutated and the stored Pipeline
/// row is preserved.
pub fn Emit_Verification_With_Bypass(
	Root: &std::path::Path,

	Selection: Option<Selection>,

	Test: Option<Test_Selection>,

	Parallel_Lanes: Option<usize>,

	Bypass: bool,
) -> Result<Report, String> {
	let mut Sample = Preserve_Pipeline(
		Root,
		Verification_Sample(Root, Selection, Test, Parallel_Lanes),
	);

	Clear_Release_Prune(&mut Sample);

	if Bypass {
		Clear_Bypass_Prune(&mut Sample);
	}

	let Report = Build(&Sample);

	Write_Report(Root, &Report)?;

	Ok(Report)
}

/// Build a sample from existing stage trace JSONL files.
pub fn Sample_From_Traces(
	Paths: &[std::path::PathBuf],
) -> Result<Sample, String> {
	Ok(Sample { Stages: Load_Traces(Paths)?, ..Default::default() })
}

/// Deterministic pretty JSON with a trailing newline.
pub fn Render_JSON(Report: &Report) -> String {
	let mut Text = serde_json::to_string_pretty(Report)
		.unwrap_or_else(|_| String::from("{}"));

	Text.push('\n');

	Text
}

/// One JSONL row with its `kind` discriminator inserted; shared by every
/// metrics JSONL projection (including `Build::Pipeline::Report::To_JSONL`).
pub fn JSONL_Line(Kind: &str, Value: serde_json::Value) -> Option<String> {
	let serde_json::Value::Object(mut Object) = Value else {
		return None;
	};

	Object.insert(
		String::from("kind"),
		serde_json::Value::String(Kind.to_string()),
	);

	serde_json::to_string(&serde_json::Value::Object(Object)).ok()
}

/// One canonical JSON object per metric row in deterministic order. Existing
/// parent rows keep their keys/order; additive per-sub-row kinds
/// (`cache-shard`, `documentation-why`, `package-why` with `phase`,
/// `test-why`, `outcome-stage`, `shard-root`, `certificate-row`,
/// `pipeline-savings`, `pipeline-impact`, `pipeline-verification-prune`,
/// `pipeline-shard-provenance`, `pipeline-certificate-outcomes`,
/// `verification-prune-namespace`, `pipeline-verification-prune-namespace`,
/// `pipeline-shard-root`, `pipeline-shard-outcome`,
/// `pipeline-certificate-outcome`, `pipeline-certificate-cache`,
/// `pipeline-certificate-cache-row`, `pipeline-certificate-collector` and
/// `pipeline-certificate-collector-row`) are appended after the existing
/// lines.
pub fn Render_JSONL(Report: &Report) -> String {
	let mut Lines: Vec<String> = Vec::new();

	for Stage in &Report.Stages {
		if let Ok(Value) = serde_json::to_value(Stage) {
			if let Some(Line) = JSONL_Line("stage", Value) {
				Lines.push(Line);
			}
		}

		for Why in &Stage.Why {
			let Value = serde_json::json!({
				"count":Why.Count,
				"owner":&Stage.Owner,
				"reason":&Why.Reason,
				"stage":&Stage.Stage,
			});

			if let Some(Line) = JSONL_Line("why", Value) {
				Lines.push(Line);
			}
		}
	}

	if let Some(Pipeline) = &Report.Pipeline {
		for Stage in &Pipeline.Stages {
			if let Ok(Value) = serde_json::to_value(Stage) {
				if let Some(Line) = JSONL_Line("pipeline-stage", Value) {
					Lines.push(Line);
				}
			}
		}
	}

	let Optional: Vec<(&str, Option<serde_json::Value>)> = vec![
		(
			"cache",
			Report
				.Cache
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"fact-scan",
			Report
				.Fact_Scan
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"side-pass",
			Report
				.Side_Pass
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"scan",
			Report
				.Scan
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"documentation",
			Report
				.Documentation
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"package",
			Report
				.Package
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"package-prune",
			Report
				.Package_Prune
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"selection",
			Report
				.Selection
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"verification",
			Report
				.Verification
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"verification-prune",
			Report
				.Verification_Prune
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"pipeline",
			Report
				.Pipeline
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"execution",
			Report
				.Execution
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		("fanout", serde_json::to_value(&Report.Fanout).ok()),
	];

	for (Kind, Value) in Optional {
		if let Some(Value) = Value {
			if let Some(Line) = JSONL_Line(Kind, Value) {
				Lines.push(Line);
			}
		}
	}

	for Layout in &Report.Cache_Layout {
		if let Ok(Value) = serde_json::to_value(Layout) {
			if let Some(Line) = JSONL_Line("cache-layout", Value) {
				Lines.push(Line);
			}
		}
	}

	if let Some(Test) =
		Report.Verification.as_ref().and_then(|Each| Each.Test.as_ref())
	{
		if let Ok(Value) = serde_json::to_value(Test) {
			if let Some(Line) = JSONL_Line("test", Value) {
				Lines.push(Line);
			}
		}
	}

	if let Some(Verification) = Report.Verification.as_ref() {
		for Shard in &Verification.Shard_Provenance {
			if let Ok(Value) = serde_json::to_value(Shard) {
				if let Some(Line) = JSONL_Line("shard-provenance", Value) {
					Lines.push(Line);
				}
			}
		}

		for Outcome in &Verification.Certificate_Outcomes {
			if let Ok(Value) = serde_json::to_value(Outcome) {
				if let Some(Line) = JSONL_Line("certificate-outcome", Value) {
					Lines.push(Line);
				}
			}
		}

		if let Some(Certificate) = &Verification.Certificate {
			if let Ok(Value) = serde_json::to_value(Certificate) {
				if let Some(Line) = JSONL_Line("certificate", Value) {
					Lines.push(Line);
				}
			}
		}
	}

	if let Some(Cache) = Report.Cache.as_ref() {
		for Shard in &Cache.Shards {
			if let Ok(Value) = serde_json::to_value(Shard) {
				if let Some(Line) = JSONL_Line("cache-shard", Value) {
					Lines.push(Line);
				}
			}
		}
	}

	if let Some(Documentation) = Report.Documentation.as_ref() {
		for Why in &Documentation.Why {
			let Value = serde_json::json!({
				"count":Why.Count,
				"reason":&Why.Reason,
			});

			if let Some(Line) = JSONL_Line("documentation-why", Value) {
				Lines.push(Line);
			}
		}
	}

	if let Some(Package) = Report.Package.as_ref() {
		for Why in &Package.Copy_Why {
			let Value = serde_json::json!({
				"count":Why.Count,
				"phase":"copy",
				"reason":&Why.Reason,
			});

			if let Some(Line) = JSONL_Line("package-why", Value) {
				Lines.push(Line);
			}
		}

		for Why in &Package.Stage_Why {
			let Value = serde_json::json!({
				"count":Why.Count,
				"phase":"stage",
				"reason":&Why.Reason,
			});

			if let Some(Line) = JSONL_Line("package-why", Value) {
				Lines.push(Line);
			}
		}
	}

	if let Some(Verification) = Report.Verification.as_ref() {
		for Why in &Verification.Test_Why {
			let Value = serde_json::json!({
				"count":Why.Count,
				"reason":&Why.Reason,
			});

			if let Some(Line) = JSONL_Line("test-why", Value) {
				Lines.push(Line);
			}
		}

		for Stage in &Verification.Outcome_Stages {
			if let Ok(Value) = serde_json::to_value(Stage) {
				if let Some(Line) = JSONL_Line("outcome-stage", Value) {
					Lines.push(Line);
				}
			}
		}

		for Root in &Verification.Shard_Roots {
			if let Ok(Value) = serde_json::to_value(Root) {
				if let Some(Line) = JSONL_Line("shard-root", Value) {
					Lines.push(Line);
				}
			}
		}

		if let Some(Certificate) = &Verification.Certificate {
			for Row in &Certificate.Certificates {
				if let Ok(Value) = serde_json::to_value(Row) {
					if let Some(Line) = JSONL_Line("certificate-row", Value) {
						Lines.push(Line);
					}
				}
			}
		}
	}

	if let Some(Pipeline) = Report.Pipeline.as_ref() {
		if let Ok(Value) = serde_json::to_value(&Pipeline.Savings) {
			if let Some(Line) = JSONL_Line("pipeline-savings", Value) {
				Lines.push(Line);
			}
		}

		if let Some(Impact) = &Pipeline.Impact {
			if let Ok(Value) = serde_json::to_value(Impact) {
				if let Some(Line) = JSONL_Line("pipeline-impact", Value) {
					Lines.push(Line);
				}
			}
		}

		if let Some(Prune) = &Pipeline.Verification_Prune {
			if let Ok(Value) = serde_json::to_value(Prune) {
				if let Some(Line) =
					JSONL_Line("pipeline-verification-prune", Value)
				{
					Lines.push(Line);
				}
			}
		}

		if let Some(Shard) = &Pipeline.Shard_Provenance {
			if let Some(Line) = JSONL_Line(
				"pipeline-shard-provenance",
				serde_json::json!({ "shard_provenance": Shard }),
			) {
				Lines.push(Line);
			}
		}

		if let Some(Certificate) = &Pipeline.Certificate_Outcomes {
			if let Some(Line) = JSONL_Line(
				"pipeline-certificate-outcomes",
				serde_json::json!({ "certificate_outcomes": Certificate }),
			) {
				Lines.push(Line);
			}
		}
	}

	if let Some(Prune) = Report.Verification_Prune.as_ref() {
		for Namespace in &Prune.Namespaces {
			if let Ok(Value) = serde_json::to_value(Namespace) {
				if let Some(Line) =
					JSONL_Line("verification-prune-namespace", Value)
				{
					Lines.push(Line);
				}
			}
		}
	}

	if let Some(Pipeline) = Report.Pipeline.as_ref() {
		if let Some(Prune) = &Pipeline.Verification_Prune {
			for Namespace in &Prune.Namespaces {
				if let Ok(Value) = serde_json::to_value(Namespace) {
					if let Some(Line) = JSONL_Line(
						"pipeline-verification-prune-namespace",
						Value,
					) {
						Lines.push(Line);
					}
				}
			}
		}
	}

	if let Some(Pipeline) = Report.Pipeline.as_ref() {
		if let Some(Shard) = &Pipeline.Shard_Provenance {
			if let Some(Roots) = Shard["shards"].as_array() {
				for Each in Roots {
					if let Some(Line) =
						JSONL_Line("pipeline-shard-root", Each.clone())
					{
						Lines.push(Line);
					}
				}
			}

			if let Some(Outcomes) = Shard["shard_outcomes"].as_array() {
				for Each in Outcomes {
					if let Some(Line) =
						JSONL_Line("pipeline-shard-outcome", Each.clone())
					{
						Lines.push(Line);
					}
				}
			}

			if let Some(Outcomes) = Shard["certificate_outcomes"].as_array() {
				for Each in Outcomes {
					if let Some(Line) =
						JSONL_Line("pipeline-certificate-outcome", Each.clone())
					{
						Lines.push(Line);
					}
				}
			}

			if let Some(Cache) = Shard["certificate_cache"].as_object() {
				if let Some(Line) = JSONL_Line(
					"pipeline-certificate-cache",
					serde_json::Value::Object(Cache.clone()),
				) {
					Lines.push(Line);
				}

				if let Some(Rows) =
					Cache.get("Certificates").and_then(|Each| Each.as_array())
				{
					for Each in Rows {
						if let Some(Line) = JSONL_Line(
							"pipeline-certificate-cache-row",
							Each.clone(),
						) {
							Lines.push(Line);
						}
					}
				}
			}
		}

		if let Some(Certificate) = &Pipeline.Certificate_Outcomes {
			if let Some(Collector) = Certificate["collector"].as_object() {
				if let Some(Line) = JSONL_Line(
					"pipeline-certificate-collector",
					serde_json::Value::Object(Collector.clone()),
				) {
					Lines.push(Line);
				}

				if let Some(Rows) = Collector
					.get("Certificates")
					.and_then(|Each| Each.as_array())
				{
					for Each in Rows {
						if let Some(Line) = JSONL_Line(
							"pipeline-certificate-collector-row",
							Each.clone(),
						) {
							Lines.push(Line);
						}
					}
				}
			}

			if let Some(Outcomes) = Certificate["outcomes"].as_array() {
				for Each in Outcomes {
					if let Some(Line) =
						JSONL_Line("pipeline-certificate-outcome", Each.clone())
					{
						Lines.push(Line);
					}
				}
			}
		}
	}

	if Lines.is_empty() {
		return String::new();
	}

	let mut Text = Lines.join("\n");

	Text.push('\n');

	Text
}

/// Cache reuse counts over the shared verification ledger rows of one report.
pub fn Cache_Savings(Report: &Report) -> serde_json::Value {
	let (
		Total,
		Hits,
		Repairs,
		Misses,
		Skips,
		Uncached,
		Passed,
		Failed,
		By_Stage,
	) = match &Report.Verification {
		Some(Each) => {
			(
				Each.Outcomes_Total,
				Each.Outcomes_Hits,
				Each.Outcomes_Repairs,
				Each.Outcomes_Misses,
				Each.Outcomes_Skips,
				Each.Outcomes_Uncached,
				Each.Outcomes_Passed,
				Each.Outcomes_Failed,
				Each.Outcome_Stages.as_slice(),
			)
		},

		None => (0, 0, 0, 0, 0, 0, 0, 0, &[][..]),
	};

	let By_Stage: Vec<serde_json::Value> = By_Stage
		.iter()
		.map(|Each| {
			serde_json::json!({
				"hits":Each.Hits,
				"misses":Each.Misses,
				"passed":Each.Passed,
				"stage":Each.Stage,
				"total":Each.Total,
			})
		})
		.collect();

	serde_json::json!({
		"by_stage":By_Stage,
		"failed":Failed,
		"hits":Hits,
		"misses":Misses,
		"passed":Passed,
		"repairs":Repairs,
		"reused":Hits + Repairs,
		"skips":Skips,
		"total":Total,
		"uncached":Uncached,
	})
}

/// Per-run cache savings over stage rows whose `Stage` starts with `Prefix`.
pub fn Run_Savings(Report: &Report, Prefix: &str) -> serde_json::Value {
	let mut Counts = Stage_Cache_Counts::default();

	let mut Hit_Wall = 0u64;

	let mut Rebuild_Wall = 0u64;

	let mut Runs = 0u64;

	for Row in
		Report.Stages.iter().filter(|Each| Each.Stage.starts_with(Prefix))
	{
		Runs += Row.Runs;

		Counts.Add_Row(Row);

		Hit_Wall += Row.Hit_Wall_Millis;

		Rebuild_Wall += Row.Rebuild_Wall_Millis;
	}

	serde_json::json!({
		"failed":Counts.Failed.Value(),
		"hit_wall_millis":Hit_Wall,
		"hits":Counts.Hits.Value(),
		"misses":Counts.Misses.Value(),
		"prefix":Prefix,
		"rebuild_wall_millis":Rebuild_Wall,
		"repairs":Counts.Repairs.Value(),
		"runs":Runs,
		"skips":Counts.Skips.Value(),
		"uncached":Counts.Uncached.Value(),
	})
}

/// Combined selection/cache savings object for JSON report extras; when the
/// report carries Impact closure counts, an additive `impact` object is
/// included and the existing `cache`/`run`/`selection` keys are unchanged.
pub fn Savings_JSON(
	Report: &Report,

	Selection_JSON: Option<serde_json::Value>,

	Prefix: &str,
) -> serde_json::Value {
	let mut Out = serde_json::json!({
		"cache":Cache_Savings(Report),
		"run":Run_Savings(Report, Prefix),
		"selection":Selection_JSON,
	});

	if let Some(Impact) = Report
		.Selection
		.as_ref()
		.and_then(|Each| Each.Selection.Impact.as_ref())
	{
		if let Some(Object) = Out.as_object_mut() {
			Object.insert(
				String::from("impact"),
				serde_json::to_value(Impact).unwrap_or(serde_json::Value::Null),
			);
		}
	}

	Out
}

/// One-line selection/cache savings summary for text reports; appends the
/// Impact closure counts when the report carries them, leaving the existing
/// text unchanged otherwise.
pub fn Savings_Summary(
	Report: &Report,

	Selection_JSON: Option<serde_json::Value>,

	Prefix: &str,
) -> String {
	let Cache = Cache_Savings(Report);

	let Run = Run_Savings(Report, Prefix);

	let Selection_Text = match Selection_JSON {
		Some(Savings) => {
			format!(
				"selection={} validators={}/{} gates={}/{} rows={}/{}",
				Savings["mode"].as_str().unwrap_or("-"),
				Savings["validators"]["selected"].as_u64().unwrap_or(0),
				Savings["validators"]["total"].as_u64().unwrap_or(0),
				Savings["gates"]["selected"].as_u64().unwrap_or(0),
				Savings["gates"]["total"].as_u64().unwrap_or(0),
				Savings["rows"]["selected"].as_u64().unwrap_or(0),
				Savings["rows"]["total"].as_u64().unwrap_or(0),
			)
		},

		None => String::from("selection=full"),
	};

	let Impact_Text = match Report
		.Selection
		.as_ref()
		.and_then(|Each| Each.Selection.Impact.as_ref())
	{
		Some(Impact) => {
			format!(
				" impact_total={} impact_owners={} impact_fact_families={} impact_producers={} impact_artifacts={} impact_stages={} impact_shards={} impact_cross_owner={} impact_cross_shard={}",
				Impact.Total.Value(),
				Impact.Owners.Value(),
				Impact.Fact_Families.Value(),
				Impact.Producers.Value(),
				Impact.Artifacts.Value(),
				Impact.Stages.Value(),
				Impact.Shards.Value(),
				Impact.Cross_Owner.Value(),
				Impact.Cross_Shard.Value(),
			)
		},

		None => String::new(),
	};

	format!(
		"{Selection_Text} cache_total={} cache_hits={} cache_misses={} run_stages={} run_hits={} run_misses={} run_uncached={}{Impact_Text}",
		Cache["total"].as_u64().unwrap_or(0),
		Cache["hits"].as_u64().unwrap_or(0),
		Cache["misses"].as_u64().unwrap_or(0),
		Run["runs"].as_u64().unwrap_or(0),
		Run["hits"].as_u64().unwrap_or(0),
		Run["misses"].as_u64().unwrap_or(0),
		Run["uncached"].as_u64().unwrap_or(0),
	)
}

/// Store one metrics report in the existing `performance` stage-cache
/// namespace.
pub fn Write_Report(
	Root: &std::path::Path,

	Report: &Report,
) -> Result<(), String> {
	::PerformanceCore::Store::Write_As(
		Root,
		::PerformanceCore::Contract::Metrics_Report_Name,
		Report,
	)
}

/// Read the stored metrics report; miss or stale is `None`.
pub fn Read_Report(Root: &std::path::Path) -> Result<Option<Report>, String> {
	::PerformanceCore::Store::Read_As(
		Root,
		::PerformanceCore::Contract::Metrics_Report_Name,
	)
}

/// Store one metrics baseline in the existing `performance` stage-cache
/// namespace.
pub fn Write_Baseline(
	Root: &std::path::Path,

	Report: &Report,
) -> Result<(), String> {
	::PerformanceCore::Store::Write_As(
		Root,
		::PerformanceCore::Contract::Metrics_Baseline_Name,
		Report,
	)
}

/// Read the stored metrics baseline; miss or stale is `None`.
pub fn Read_Baseline(Root: &std::path::Path) -> Result<Option<Report>, String> {
	::PerformanceCore::Store::Read_As(
		Root,
		::PerformanceCore::Contract::Metrics_Baseline_Name,
	)
}

/// Check the stored metrics report against the stored baseline when both exist.
pub fn Check(Root: &std::path::Path) -> Result<(), String> {
	let Some(Report) = Read_Report(Root)? else {
		return Ok(());
	};

	let Some(Baseline) = Read_Baseline(Root)? else {
		return Ok(());
	};

	super::Metrics::Budget::Check(&Report, &Baseline)
}

pub mod Budget;

pub mod Certificate;

pub use ::PerformanceDocumentation as Documentation;

pub mod Package;

pub mod Side_Pass;

#[cfg(test)]
mod Test {
	use super::{Build, Render_JSON, Render_JSONL, Sample, Schema, Selection};

	fn Record(
		Stage: &str,

		Owner: &str,

		Cache: Hosted::Stage::Cache_Status,

		Why: Hosted::Stage::Why_Rebuilt,

		Wall: u64,
	) -> Hosted::Stage::Record {
		Hosted::Stage::Record {
			Stage: Stage.to_string(),

			Owner: Owner.to_string(),

			Timestamp_Millis: 0,

			Wall_Millis: Wall,

			CPU_Millis: Some(Wall),

			Peak_Memory_Bytes: Some(1024),

			Input_Digest: None,

			Output_Digest: None,

			Cache,

			Why_Rebuilt: Why,

			Changed: false,

			Success: true,
		}
	}

	#[test]
	fn Build_Aggregates_Stage_Cache_Why_And_Fanout() {
		let Sample = Sample {
			Stages: vec![
				Record(
					"Maintain.Gate",
					"Element/Maintain/Configuration/Source/Gate.rs",
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					5,
				),
				Record(
					"Maintain.Gate",
					"Element/Maintain/Configuration/Source/Gate.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Input_Changed,
					20,
				),
				Record(
					"Maintain.Documentation.Render",
					"Element/Maintain/Configuration/Source/Documentation/Render.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Cold,
					30,
				),
			],

			..Default::default()
		};

		let Report = Build(&Sample);

		assert_eq!(Report.Schema, Schema);

		assert_eq!(Report.Stages.len(), 2);

		let Gate = Report
			.Stages
			.iter()
			.find(|Each| Each.Stage == "Maintain.Gate")
			.expect("gate row");

		assert_eq!(Gate.Runs, 2);

		assert_eq!(Gate.Hits, 1);

		assert_eq!(Gate.Misses, 1);

		assert_eq!(Gate.Wall_Millis, 25);

		assert_eq!(Gate.Wall_Millis_Max, 20);

		assert_eq!(Gate.Hit_Wall_Millis, 5);

		assert_eq!(Gate.Rebuild_Wall_Millis, 20);

		assert_eq!(Gate.Why.len(), 2);

		assert_eq!(Report.Fanout.Stages, 2);

		assert_eq!(Report.Fanout.Owners, 2);

		assert_eq!(Report.Fanout.Runs, 3);
	}

	#[test]
	fn Build_Projects_Selection_And_Outcome_Reuse() {
		let Sample = Sample {
			Stages: vec![
				Record(
					"Maintain.Validate",
					"Element/Maintain/Configuration/Source/Validate.rs",
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					1,
				),
				Record(
					"Maintain.Validate",
					"Element/Maintain/Configuration/Source/Validate.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Input_Changed,
					2,
				),
			],

			Selection: Some(Selection {
				Mode: String::from("selected"),

				Changed_Files: 2,

				Selected_Total: 7,

				..Default::default()
			}),

			..Default::default()
		};

		let Report = Build(&Sample);

		let Selection = Report.Selection.as_ref().expect("selection");

		assert_eq!(Selection.Outcome_Runs, 2);

		assert_eq!(Selection.Outcome_Hits, 1);

		assert_eq!(Selection.Outcome_Executed, 1);
	}

	#[test]
	fn Render_JSON_And_JSONL_Are_Deterministic() {
		let Report = Build(&Sample {
			Stages: vec![Record(
				"Maintain.Package.Copy",
				"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
				Hosted::Stage::Cache_Status::Hit,
				Hosted::Stage::Why_Rebuilt::Current,
				4,
			)],

			..Default::default()
		});

		let JSON = Render_JSON(&Report);

		assert!(JSON.ends_with('\n'));

		assert!(JSON.contains("\"Schema\": \"land.performance.metrics/1\""));

		let Lines = Render_JSONL(&Report);

		let Lines: Vec<&str> = Lines.lines().collect();

		assert!(Lines.iter().any(|Each| Each.contains("\"kind\":\"stage\"")));

		assert!(Lines.iter().any(|Each| Each.contains("\"kind\":\"why\"")));

		assert!(Lines.iter().any(|Each| Each.contains("\"kind\":\"fanout\"")));

		assert_eq!(Render_JSONL(&Report), Render_JSONL(&Report));
	}

	#[test]
	fn Build_Projects_Package_Copy_Stage_Reuse_Why_And_Budgets() {
		let Row = super::Package::Row {
			Copy_Hits: 1,

			Copy_Misses: 1,

			Stage_Hits: 1,

			Stage_Misses: 1,

			Reused: 3,

			Copied: 2,

			Removed: 1,

			Reused_Bytes: 30,

			Copied_Bytes: 20,

			Copy_Wall_Millis: 5,

			Copy_Wall_Millis_Max: 4,

			Stage_Wall_Millis: 9,

			Stage_Wall_Millis_Max: 7,

			Copy_Changed: 1,

			Stage_Changed: 1,

			Copy_Why: vec![super::Why_Row {
				Reason: String::from("cold"),

				Count: 1,
			}],

			Stage_Why: vec![super::Why_Row {
				Reason: String::from("input-changed"),

				Count: 1,
			}],
			..Default::default()
		};

		let Report =
			Build(&Sample { Package: Some(Row.clone()), ..Default::default() });

		assert_eq!(Report.Package, Some(Row));

		let JSONL = Render_JSONL(&Report);

		assert!(
			JSONL.lines().any(|Each| Each.contains("\"kind\":\"package\""))
		);

		assert_eq!(
			super::Budget::Value(&Report, "package.copy-misses"),
			Some(1)
		);

		assert_eq!(
			super::Budget::Value(&Report, "package.stage-misses"),
			Some(1)
		);

		assert_eq!(
			super::Budget::Value(&Report, "package.copied-files"),
			Some(2)
		);

		assert_eq!(
			super::Budget::Value(&Report, "package.copied-bytes"),
			Some(20)
		);

		assert_eq!(
			super::Budget::Value(&Report, "package.copy-wall-millis"),
			Some(5)
		);

		assert_eq!(
			super::Budget::Value(&Report, "package.stage-wall-millis"),
			Some(9)
		);

		assert_eq!(
			super::Budget::Value(&Report, "reuse.package-misses"),
			Some(2)
		);

		// Trace-only reports fold Maintain.Package* stage rows when no
		// collector row was supplied, and never double-count when the collector
		// row exists.
		let Folded = Build(&Sample {
			Stages: vec![
				Record(
					"Maintain.Package.Copy",
					"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					3,
				),
				Record(
					"Maintain.Package",
					"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Cold,
					7,
				),
			],
			..Default::default()
		});

		let Package = Folded.Package.as_ref().expect("folded package row");

		assert_eq!(Package.Copy_Hits, 1);

		assert_eq!(Package.Stage_Misses, 1);

		assert_eq!(Package.Copy_Wall_Millis, 3);

		assert_eq!(Package.Stage_Wall_Millis, 7);

		assert_eq!(Package.Stage_Wall_Millis_Max, 7);

		assert!(Package.Copy_Why.iter().any(|Each| Each.Reason == "current"));

		assert!(Package.Stage_Why.iter().any(|Each| Each.Reason == "cold"));

		let With_Row = Build(&Sample {
			Stages: vec![Record(
				"Maintain.Package.Copy",
				"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Input_Changed,
				11,
			)],
			Package: Some(super::Package::Row {
				Copy_Hits: 1,
				..Default::default()
			}),
			..Default::default()
		});

		let Package = With_Row.Package.as_ref().expect("collector row");

		assert_eq!(Package.Copy_Hits, 1);

		assert_eq!(Package.Copy_Misses, 0);

		assert_eq!(Package.Copy_Wall_Millis, 0);

		let Empty = Build(&Sample::default());

		assert!(Empty.Package.is_none());

		assert_eq!(super::Budget::Value(&Empty, "package.copy-misses"), None);

		assert_eq!(super::Budget::Value(&Empty, "reuse.package-misses"), None);
	}

	#[test]
	fn Build_Projects_Package_Prune_Invalidated_And_Budgets() {
		let Prune = crate::Build::Package::Cache::Prune_Report {
			Scanned: 5,

			Kept: 2,

			Pruned: 2,

			Corrupt: 1,

			Failed: 0,

			Objects_Removed: 3,

			Reclaimed_Bytes: 4096,

			Invalidated: 2,
			..Default::default()
		};

		let Report = Build(&Sample {
			Stages: vec![Record(
				"Maintain.Package.CachePrune",
				"Element/Maintain/Configuration/Source/Build/Package/Cache.rs",
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
				2,
			)],
			Package_Prune: Some(Prune.clone()),
			..Default::default()
		});

		assert_eq!(Report.Package_Prune, Some(Prune));

		// The CachePrune maintenance row stays a separate Stage row and never
		// creates a Package copy/stage row or a package copy miss.
		assert!(Report.Package.is_none());

		assert_eq!(
			super::Budget::Value(&Report, "reuse.package-misses"),
			Some(0)
		);

		let JSON = Render_JSON(&Report);

		assert!(JSON.contains("\"Package_Prune\""));

		let JSONL = Render_JSONL(&Report);

		assert!(
			JSONL
				.lines()
				.any(|Each| Each.contains("\"kind\":\"package-prune\""))
		);

		assert_eq!(
			super::Budget::Value(&Report, "package.prune-pruned"),
			Some(2)
		);

		assert_eq!(
			super::Budget::Value(&Report, "package.prune-corrupt"),
			Some(1)
		);

		assert_eq!(
			super::Budget::Value(&Report, "package.prune-failed"),
			Some(0)
		);

		assert_eq!(
			super::Budget::Value(&Report, "package.prune-reclaimed-bytes"),
			Some(4096)
		);

		assert_eq!(
			super::Budget::Value(&Report, "package.prune-invalidated"),
			Some(2)
		);

		let Empty = Build(&Sample::default());

		assert!(Empty.Package_Prune.is_none());

		assert_eq!(super::Budget::Value(&Empty, "package.prune-pruned"), None);

		assert_eq!(
			super::Budget::Value(&Empty, "package.prune-invalidated"),
			None
		);

		let JSON = Prune.To_JSON();

		assert_eq!(JSON["invalidated"], 2);

		assert_eq!(JSON["schema"], "Land.PackageCachePrune/1");
	}

	#[test]
	fn Build_Projects_Test_Verification_Outcomes_And_Full_Release_Reporting() {
		let mut Failed = Record(
			"Maintain.Test",
			"Element/Maintain/Configuration/Source/Test/Shard.rs",
			Hosted::Stage::Cache_Status::Uncached,
			Hosted::Stage::Why_Rebuilt::Always_Run,
			30,
		);

		Failed.Success = false;

		let Sample = Sample {
			Stages: vec![
				Record(
					"Maintain.Test",
					"Element/Maintain/Configuration/Source/Test/Impact.rs",
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					5,
				),
				Record(
					"Maintain.Test",
					"Element/Maintain/Configuration/Source/Test/Impact.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Input_Changed,
					20,
				),
				Failed,
				Record(
					"Maintain.Validate",
					"Element/Maintain/Configuration/Source/Validate.rs",
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					1,
				),
				Record(
					"Maintain.Gate",
					"Element/Maintain/Configuration/Source/Gate.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Cold,
					2,
				),
			],

			Selection: Some(super::Selection {
				Mode: String::from("selected"),

				Selected_Total: 3,

				..Default::default()
			}),

			Test: Some(super::Test_Selection {
				Mode: String::from("selected"),

				Selected_Suites: 3,

				Rust_Suites: 1,

				Vitest_Suites: 1,

				TypeScript_Suites: 1,

				Executed: 2,

				Passed: 1,

				Cached: 1,

				Failed: 1,

				..Default::default()
			}),

			Parallel_Lanes: Some(2),

			..Default::default()
		};

		let Report = Build(&Sample);

		let Verification = Report.Verification.as_ref().expect("verification");

		assert_eq!(Verification.Test_Runs, 3);

		assert_eq!(Verification.Test_Hits, 1);

		assert_eq!(Verification.Test_Misses, 1);

		assert_eq!(Verification.Test_Uncached, 1);

		assert_eq!(Verification.Test_Failed, 1);

		assert_eq!(Verification.Test_Wall_Millis, 55);

		assert_eq!(Verification.Test_Hit_Wall_Millis, 5);

		assert_eq!(Verification.Test_Rebuild_Wall_Millis, 50);

		assert_eq!(Verification.Shard_Runs, 1);

		assert_eq!(Verification.Shard_Failed, 1);

		assert_eq!(Verification.Shard_Wall_Millis, 30);

		assert_eq!(Verification.Parallel_Lanes, 2);

		let Selection = Report.Selection.as_ref().expect("selection");

		assert_eq!(Selection.Outcome_Runs, 5);

		assert_eq!(Selection.Outcome_Hits, 2);

		assert_eq!(Selection.Outcome_Executed, 3);

		let Lines = Render_JSONL(&Report);

		assert!(
			Lines
				.lines()
				.any(|Each| Each.contains("\"kind\":\"verification\""))
		);

		assert!(Lines.lines().any(|Each| Each.contains("\"kind\":\"test\"")));

		let Full = Build(&Sample {
			Stages: vec![
				Record(
					"Maintain.Test",
					"Element/Maintain/Configuration/Source/Test/Impact.rs",
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Always_Run,
					10,
				),
				Record(
					"Maintain.Test",
					"Element/Maintain/Configuration/Source/Test/Shard.rs",
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Always_Run,
					12,
				),
			],

			Test: Some(super::Test_Selection {
				Mode: String::from("full"),

				Full: true,

				Release: true,

				Selected_Suites: 2,

				Executed: 2,

				Passed: 2,

				Cached: 0,

				Failed: 0,

				..Default::default()
			}),

			..Default::default()
		});

		let Verification =
			Full.Verification.as_ref().expect("full verification");

		assert_eq!(Verification.Test_Hits, 0);

		assert_eq!(Verification.Test_Uncached, 2);

		assert_eq!(Verification.Test_Rebuild_Wall_Millis, 22);

		let Test = Verification.Test.as_ref().expect("full test selection");

		assert!(Test.Full);

		assert!(Test.Release);

		assert_eq!(Test.Cached, 0);

		assert_eq!(Test.Executed, 2);
	}

	#[test]
	fn Build_Projects_Scan_Cache_Metrics_And_Savings_Projection() {
		let Outcome =
			|Stage: &str, Cache: Hosted::Stage::Cache_Status, Passed: bool| {
				crate::Validate::Incremental::Outcome_Row {
					Stage: Stage.to_string(),

					Name: String::from("check"),

					Namespace: String::from("maintain-gate"),

					Generator: String::new(),

					Input_Digest: String::new(),

					Configuration_Digest: String::new(),

					Output_Digest: String::new(),

					Passed,

					Cache,

					Why: Hosted::Stage::Why_Rebuilt::Current,
				}
			};

		let Sample = Sample {
			Stages: vec![
				Record(
					"Maintain.Gate",
					"Element/Maintain/Configuration/Source/Gate.rs",
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					7,
				),
				Record(
					"Maintain.Gate",
					"Element/Maintain/Configuration/Source/Gate.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Input_Changed,
					11,
				),
			],

			Scan: Some(Hosted::Scan::Metrics::Snapshot {
				File_Hits: 2,
				File_Misses: 3,
				Parsed_Errors: 1,
				..Default::default()
			}),

			Outcomes: vec![
				Outcome(
					"Maintain.Gate",
					Hosted::Stage::Cache_Status::Hit,
					true,
				),
				Outcome(
					"Maintain.Gate",
					Hosted::Stage::Cache_Status::Miss,
					false,
				),
			],

			..Default::default()
		};

		let Report = Build(&Sample);

		let Scan = Report.Scan.as_ref().expect("scan row");

		assert_eq!(Scan.File_Misses, 3);

		assert_eq!(
			crate::Performance::Metrics::Budget::Value(
				&Report,
				"scan.file-misses"
			),
			Some(3)
		);

		assert_eq!(
			crate::Performance::Metrics::Budget::Value(
				&Report,
				"scan.parsed-errors"
			),
			Some(1)
		);

		let Verification = Report.Verification.as_ref().expect("verification");

		assert_eq!(Verification.Outcomes_Hits, 1);

		assert_eq!(Verification.Outcomes_Misses, 1);

		assert_eq!(Verification.Outcomes_Passed, 1);

		assert_eq!(Verification.Outcomes_Failed, 1);

		assert_eq!(Verification.Outcome_Stages.len(), 1);

		let Cache = super::Cache_Savings(&Report);

		assert_eq!(Cache["hits"], 1);

		assert_eq!(Cache["misses"], 1);

		assert_eq!(Cache["reused"], 1);

		let Run = super::Run_Savings(&Report, "Maintain.Gate");

		assert_eq!(Run["runs"], 2);

		assert_eq!(Run["hits"], 1);

		assert_eq!(Run["rebuild_wall_millis"], 11);

		let Savings = super::Savings_JSON(&Report, None, "Maintain.Gate");

		assert_eq!(Savings["cache"]["total"], 2);

		assert!(
			super::Savings_Summary(&Report, None, "Maintain.Gate")
				.contains("selection=full")
		);
	}

	#[test]
	fn Process_Sample_Reads_FactScan_Shared_Snapshot_With_Override() {
		let Metrics = Hosted::FactScan::Metrics::Shared();

		Metrics.Clear();

		assert!(super::Process_Sample(None, None).Fact_Scan.is_none());

		Metrics.Record(&Hosted::FactScan::Stats::FactScanStatsRow {
			Files: 5,
			Index_Misses: 4,
			Garbage_Collected: 2,
			..Default::default()
		});

		let Sampled = super::Process_Sample(None, None);

		let Fact = Sampled.Fact_Scan.as_ref().expect("fact snapshot");

		assert_eq!(Fact.Files, 5);

		assert_eq!(Fact.Index_Misses, 4);

		assert_eq!(Fact.Garbage_Collected, 2);

		let Report = Build(&Sampled);

		assert_eq!(
			crate::Performance::Metrics::Budget::Value(
				&Report,
				"fact.index-misses"
			),
			Some(4)
		);

		let Override = super::Process_Sample(
			None,
			Some(Hosted::FactScan::Stats::FactScanStatsRow {
				Files: 9,
				..Default::default()
			}),
		);

		assert_eq!(Override.Fact_Scan.expect("override").Files, 9);

		Metrics.Clear();

		assert!(super::Process_Sample(None, None).Fact_Scan.is_none());
	}

	#[test]
	fn Savings_Projections_Expose_Validate_Report_Keys() {
		let Report = Build(&Sample {
			Stages: vec![Record(
				"Maintain.Gate",
				"Element/Maintain/Configuration/Source/Gate.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Cold,
				9,
			)],

			..Default::default()
		});

		let Cache = super::Cache_Savings(&Report);

		for Key in [
			"by_stage", "failed", "hits", "misses", "passed", "repairs",
			"reused", "skips", "total", "uncached",
		] {
			assert!(Cache.get(Key).is_some(), "cache key {Key}");
		}

		let Run = super::Run_Savings(&Report, "Maintain.Gate");

		for Key in [
			"failed",
			"hit_wall_millis",
			"hits",
			"misses",
			"prefix",
			"rebuild_wall_millis",
			"repairs",
			"runs",
			"skips",
			"uncached",
		] {
			assert!(Run.get(Key).is_some(), "run key {Key}");
		}

		let Savings = super::Savings_JSON(&Report, None, "Maintain.Gate");

		for Key in ["cache", "run", "selection"] {
			assert!(Savings.get(Key).is_some(), "savings key {Key}");
		}
	}

	#[test]
	fn Build_Projects_Documentation_Cache_Reuse_Why_And_Budgets() {
		let Sample = Sample {
			Stages: vec![
				Record(
					"Maintain.Documentation.Render.Alpha",
					"Element/Maintain/Configuration/Source/Documentation/Render.rs",
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					5,
				),
				Record(
					"Maintain.Documentation.Render.Beta",
					"Element/Maintain/Configuration/Source/Documentation/Render.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Input_Changed,
					7,
				),
				Record(
					"Maintain.Documentation.Publish.Alpha",
					"Element/Maintain/Configuration/Source/Documentation/Publish/Verify.rs",
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					3,
				),
				Record(
					"Maintain.Documentation.Publish.Docs",
					"Element/Maintain/Configuration/Source/Template/Docs/Verify.rs",
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Always_Run,
					2,
				),
				Record(
					"Maintain.Documentation.Gc",
					"Element/Maintain/Configuration/Source/Documentation/Render/Gc.rs",
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Always_Run,
					1,
				),
				Record(
					"Maintain.Documentation.Gc.Pruned",
					"Element/Maintain/Configuration/Source/Documentation/Render/Gc.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Output_Changed,
					1,
				),
				Record(
					"Maintain.Documentation.Publish.Gc.Pruned",
					"Element/Maintain/Configuration/Source/Documentation/Publish/Gc.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Output_Changed,
					1,
				),
			],

			Documentation: Some(super::Documentation::Row {
				Template_Card_Hits: 3,
				Template_Card_Misses: 1,
				Manual_Page_Hits: 4,
				Manual_Page_Misses: 2,
				Coverage_Matrix_Fix_Hits: 1,
				Coverage_Matrix_Fix_Misses: 1,
				Reused_Cards: 3,
				Rendered_Cards: 1,
				Reused_Pages: 4,
				Rendered_Pages: 2,
				Why: vec![super::Why_Row {
					Reason: String::from("input-changed"),
					Count: 1,
				}],
				..Default::default()
			}),

			..Default::default()
		};

		let Report = Build(&Sample);

		let Documentation =
			Report.Documentation.as_ref().expect("documentation row");

		assert_eq!(Documentation.Template_Card_Hits, 3);

		assert_eq!(Documentation.Template_Card_Misses, 1);

		assert_eq!(Documentation.Manual_Page_Hits, 4);

		assert_eq!(Documentation.Manual_Page_Misses, 2);

		assert_eq!(Documentation.Reused_Cards, 3);

		assert_eq!(Documentation.Rendered_Cards, 1);

		assert_eq!(Documentation.Reused_Pages, 4);

		assert_eq!(Documentation.Rendered_Pages, 2);

		assert_eq!(Documentation.Documentation_Hits, 1);

		assert_eq!(Documentation.Documentation_Misses, 1);

		assert_eq!(Documentation.Publish_Hits, 1);

		assert_eq!(Documentation.Publish_Verified, 2);

		assert_eq!(Documentation.Documentation_Gc_Runs, 1);

		assert_eq!(Documentation.Documentation_Gc_Pruned, 1);

		assert_eq!(Documentation.Publish_Gc_Pruned, 1);

		assert!(
			Documentation.Why.iter().any(|Each| {
				Each.Reason == "input-changed" && Each.Count == 1
			})
		);

		assert_eq!(
			crate::Performance::Metrics::Budget::Value(
				&Report,
				"documentation.template-card-misses"
			),
			Some(1)
		);

		assert_eq!(
			crate::Performance::Metrics::Budget::Value(
				&Report,
				"documentation.manual-page-misses"
			),
			Some(2)
		);

		assert_eq!(
			crate::Performance::Metrics::Budget::Value(
				&Report,
				"documentation.coverage-matrix-misses"
			),
			Some(1)
		);

		let Lines = Render_JSONL(&Report);

		assert!(
			Lines
				.lines()
				.any(|Each| Each.contains("\"kind\":\"documentation\""))
		);

		let Empty = Build(&Sample::default());

		assert!(Empty.Documentation.is_none());

		assert_eq!(
			crate::Performance::Metrics::Budget::Value(
				&Empty,
				"documentation.template-card-misses"
			),
			None
		);
	}

	#[test]
	fn Pipeline_Report_Projects_Stage_Status_Cache_Why_And_Savings() {
		use crate::Build::Pipeline::{
			Report as Pipeline_Report,
			Selection as Pipeline_Selection,
			Stage as Pipeline_Stage,
			Stage_Outcome,
			Status as Pipeline_Status,
		};

		let Prune = crate::Validate::Incremental::Prune_Report {
			Scanned: 4,

			Kept: 3,

			Pruned: 1,

			..Default::default()
		};

		let mut Closure = crate::Validate::Impact::Closure::Empty(
			crate::Validate::Select::Mode::Full,
		);

		Closure.Stages.push(Pipeline_Stage::Gate.ID().to_string());

		Closure.Owners.push(String::from("Maintain"));

		let Shard = serde_json::json!({
			"root": "abc",

			"shards": [{"name": "Upstream"}]
		});

		let Certificate = serde_json::json!({"generators": 2});

		let Report = Pipeline_Report {
			Selection: Some(Pipeline_Selection::Regenerate),

			Passed: true,

			Bypass: true,

			Verification_Prune: Some(Prune.clone()),

			Impact: Some(Closure),

			Shard_Provenance: Some(Shard.clone()),

			Certificate_Outcomes: Some(Certificate.clone()),

			Stages: vec![
				Stage_Outcome {
					Stage: Pipeline_Stage::OrderCheck,

					ID: Pipeline_Stage::OrderCheck.ID().to_string(),

					Status: Pipeline_Status::Resumed,

					Cache: Some(Hosted::Stage::Cache_Status::Hit),

					Why: Some(Hosted::Stage::Why_Rebuilt::Current),

					Changed: false,

					Detail: String::from("checkpoint current"),
				},
				Stage_Outcome {
					Stage: Pipeline_Stage::Codegen,

					ID: Pipeline_Stage::Codegen.ID().to_string(),

					Status: Pipeline_Status::Ran,

					Cache: None,

					Why: None,

					Changed: true,

					Detail: String::from("codegen complete"),
				},
			],
		};

		let Row = super::Pipeline_Row::From_Report(&Report);

		assert_eq!(Row.Selection.as_deref(), Some("regenerate"));

		assert!(Row.Passed);

		assert!(Row.Bypass);

		assert_eq!(
			Row.Verification_Prune.as_ref().map(|Each| Each.Pruned),
			Some(1)
		);

		assert_eq!(
			Row.Impact.as_ref().map(|Each| Each.Mode.as_str()),
			Some("full")
		);

		assert_eq!(
			Row.Impact.as_ref().map(|Each| Each.Stages.Value()),
			Some(1)
		);

		assert_eq!(
			Row.Impact.as_ref().map(|Each| Each.Owners.Value()),
			Some(1)
		);

		assert_eq!(Row.Shard_Provenance.as_ref(), Some(&Shard));

		assert_eq!(Row.Certificate_Outcomes.as_ref(), Some(&Certificate));

		let Null = Pipeline_Report {
			Shard_Provenance: None,

			Certificate_Outcomes: None,

			..Report.clone()
		};

		let Null_Row = super::Pipeline_Row::From_Report(&Null);

		assert!(Null_Row.Shard_Provenance.is_none());

		assert!(Null_Row.Certificate_Outcomes.is_none());

		assert_eq!(Row.Savings.Stages, 2);

		assert_eq!(Row.Savings.Ran, 1);

		assert_eq!(Row.Savings.Resumed, 1);

		assert_eq!(Row.Savings.Failed, 0);

		assert_eq!(Row.Savings.Hits, 1);

		assert_eq!(Row.Stages.len(), 2);

		assert_eq!(Row.Stages[0].Stage, "order-check");

		assert_eq!(Row.Stages[0].Status, "resumed");

		assert_eq!(Row.Stages[0].Cache.as_deref(), Some("hit"));

		assert_eq!(Row.Stages[0].Why.as_deref(), Some("current"));

		assert_eq!(Row.Stages[0].Detail, "checkpoint current");

		assert_eq!(Row.Stages[1].Stage, "codegen");

		assert_eq!(Row.Stages[1].Status, "ran");

		let Savings = super::Stage_Outcome_Savings(&[
			super::Stage_Outcome_Row {
				Cache: Some(Hosted::Stage::Cache_Status::Hit),
				Ran: false,
				Resumed: true,
				Failed: false,
			},
			super::Stage_Outcome_Row {
				Cache: None,
				Ran: true,
				Resumed: false,
				Failed: false,
			},
		]);

		assert_eq!(Savings["stages"], 2);

		assert_eq!(Savings["resumed"], 1);

		assert_eq!(Savings["hits"], 1);

		assert_eq!(Savings["ran"], 1);

		assert_eq!(Report.Cache_Savings(), Savings);

		let Metrics = Build(&Sample {
			Pipeline: Some(Row.clone()),

			..Default::default()
		});

		assert_eq!(Metrics.Pipeline.as_ref(), Some(&Row));

		let Lines = Render_JSONL(&Metrics);

		assert!(
			Lines.lines().any(|Each| Each.contains("\"kind\":\"pipeline\""))
		);

		assert!(
			Lines
				.lines()
				.any(|Each| Each.contains("\"kind\":\"pipeline-stage\""))
		);

		assert!(
			Lines
				.lines()
				.any(|Each| Each.contains("\"Stage\":\"order-check\""))
		);

		assert!(Render_JSON(&Metrics).contains("\"Pipeline\""));

		assert!(Render_JSONL(&Metrics).lines().any(|Each| {
			Each.contains("\"kind\":\"pipeline\"")
				&& Each.contains("\"Bypass\":true")
		}));

		assert!(Render_JSONL(&Metrics).lines().any(|Each| {
			Each.contains("\"kind\":\"pipeline\"")
				&& Each.contains("\"Pruned\":1")
				&& Each.contains("\"Mode\":\"full\"")
		}));

		assert!(Render_JSONL(&Metrics).lines().any(|Each| {
			Each.contains("\"kind\":\"pipeline\"")
				&& Each.contains("\"Shard_Provenance\"")
				&& Each.contains("\"Certificate_Outcomes\"")
		}));
	}

	#[test]
	fn Stage_Cache_Counts_And_JSONL_Line_Are_The_One_Shared_Aggregation() {
		let Report = Build(&Sample {
			Stages: vec![
				Record(
					"Maintain.Gate",
					"Element/Maintain/Configuration/Source/Gate.rs",
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					1,
				),
				Record(
					"Maintain.Gate",
					"Element/Maintain/Configuration/Source/Gate.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Cold,
					1,
				),
			],

			..Default::default()
		});

		let Run = super::Run_Savings(&Report, "Maintain.Gate");

		assert_eq!(Run["runs"], 2);

		assert_eq!(Run["hits"], 1);

		assert_eq!(Run["misses"], 1);

		let mut Counts = super::Stage_Cache_Counts::default();

		Counts.Observe(Hosted::Stage::Cache_Status::Hit);

		Counts.Observe(Hosted::Stage::Cache_Status::Miss);

		Counts.Add_Row(&Report.Stages[0]);

		assert_eq!(Counts.Hits.Value(), 2);

		assert_eq!(Counts.Misses.Value(), 2);

		let Line = super::JSONL_Line("stage", serde_json::json!({"stage":"x"}))
			.expect("jsonl line");

		assert!(Line.contains("\"kind\":\"stage\""));

		assert!(Line.contains("\"stage\":\"x\""));
	}

	#[test]
	fn Cache_Shard_Rows_Project_Compaction_Gc_And_Migration_Metrics() {
		let Snapshot = Hosted::Cache::Metrics::Snapshot {
			Garbage_Removed: 3,

			Garbage_Errors: 1,

			Migration_Migrated: 4,

			Migration_Kept: 2,

			Migration_Undecodable: 1,

			Migration_Rolled_Back: 1,

			Corruption_Isolated: 1,
			..Default::default()
		};

		let Shard = Hosted::Cache::Metrics::Shard_Snapshot {
			Label: String::from("fact-cache/base"),

			Compactions: 2,

			Compaction_Skipped: 1,

			Compaction_Reclaimed_Bytes: 4096,

			Garbage_Removed: 3,

			Migration_Migrated: 4,

			Migration_Kept: 2,

			Migration_Undecodable: 1,

			Migration_Rolled_Back: 1,

			Corruption_Isolated: 1,
			..Default::default()
		};

		let Report = Build(&Sample {
			Cache: Some(Snapshot),
			Shards: Some(vec![Shard]),
			..Default::default()
		});

		let Cache = Report.Cache.as_ref().expect("cache row");

		assert_eq!(Cache.Garbage_Removed, 3);

		assert_eq!(Cache.Garbage_Errors, 1);

		assert_eq!(Cache.Migration_Migrated, 4);

		assert_eq!(Cache.Migration_Kept, 2);

		assert_eq!(Cache.Migration_Undecodable, 1);

		assert_eq!(Cache.Migration_Rolled_Back, 1);

		assert_eq!(Cache.Corruption_Isolated, 1);

		assert_eq!(Cache.Shards.len(), 1);

		assert_eq!(Cache.Shards[0].Label, "fact-cache/base");

		assert_eq!(Cache.Shards[0].Compactions, 2);

		assert_eq!(Cache.Shards[0].Compaction_Skipped, 1);

		assert_eq!(Cache.Shards[0].Compaction_Reclaimed_Bytes, 4096);

		assert_eq!(Cache.Shards[0].Migration_Undecodable, 1);

		assert!(Render_JSON(&Report).contains("fact-cache/base"));

		let Lines = Render_JSONL(&Report);

		assert!(Lines.lines().any(|Each| {
			Each.contains("\"cache\"") && Each.contains("fact-cache/base")
		}));
	}

	#[test]
	fn Cache_Layout_Rows_Project_Usage_Metadata_And_JSONL() {
		let Root = std::env::temp_dir().join(format!(
			"land-performance-cache-layout-{}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch root");

		std::fs::write(Root.join("Cargo.toml"), "[workspace]\n")
			.expect("manifest");

		let Stage = Hosted::Cache::Layout::Directory(
			&Root,
			Hosted::Cache::Layout::Kind::Stage,
		);

		std::fs::create_dir_all(&Stage).expect("stage cache dir");

		assert!(Hosted::Cache::Metadata::Record(
			&Stage,
			"stage-cache",
			&Hosted::Cache::Metadata::Last {
				Evicted: 2,
				Corrupt_Removed: 1,
				..Default::default()
			},
		));

		let Rows = super::Cache_Layout_Rows(&Root);

		assert_eq!(Rows.len(), Hosted::Cache::Layout::All().len());

		let Stage_Row = Rows
			.iter()
			.find(|Each| Each.Kind == "stage-cache")
			.expect("stage row");

		assert!(Stage_Row.Present);

		assert_eq!(Stage_Row.Collects, 1);

		assert_eq!(Stage_Row.Last_Evicted, 2);

		assert_eq!(Stage_Row.Last_Corrupt_Removed, 1);

		assert_eq!(
			Stage_Row.Limits_Prefix.as_deref(),
			Some("LAND_STAGE_CACHE")
		);

		let Report = Build(&Sample {
			Cache: Some(Hosted::Cache::Metrics::Snapshot {
				Pruned: 5,
				Objects: 2,
				Temps: 3,
				Compaction_Reclaimed_Bytes: 4096,
				Garbage_Removed: 4,
				Corruption_Isolated: 1,
				..Default::default()
			}),

			Cache_Layout: Rows,
			..Default::default()
		});

		assert_eq!(
			Report.Cache_Layout.len(),
			Hosted::Cache::Layout::All().len()
		);

		let Lines = Render_JSONL(&Report);

		assert!(Lines.lines().any(|Each| {
			Each.contains("\"kind\":\"cache-layout\"")
				&& Each.contains("stage-cache")
		}));

		assert!(Render_JSON(&Report).contains("stage-cache"));

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn Cache_Layout_Rows_Reflect_Shared_Collect_Gc() {
		let Root = std::env::temp_dir().join(format!(
			"land-performance-cache-collect-{}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch root");

		std::fs::write(Root.join("Cargo.toml"), "[workspace]\n")
			.expect("manifest");

		let Stage = Hosted::Cache::Layout::Directory(
			&Root,
			Hosted::Cache::Layout::Kind::Stage,
		);

		let Limits = Hosted::Cache::Limits {
			Max_Entries: 1,

			Max_Age: None,

			Max_Bytes: None,

			Temp_Grace: std::time::Duration::ZERO,
			..Hosted::Cache::Limits::default()
		};

		let Manager = Hosted::Cache::Manager::Manager::New(
			&Stage,
			Hosted::Cache::Policy::CachePolicyRow::Persistent()
				.With_Limits(Limits),
		);

		let First = Hosted::Cache::Key::Key::Of(
			"layout-test",
			"first",
			"producer",
			"source",
		)
		.expect("first");

		let Second = Hosted::Cache::Key::Key::Of(
			"layout-test",
			"second",
			"producer",
			"source",
		)
		.expect("second");

		Manager.Write(&First, &serde_json::json!({ "n":1 })).expect("first");

		std::thread::sleep(std::time::Duration::from_millis(10));

		Manager.Write(&Second, &serde_json::json!({ "n":2 })).expect("second");

		let Content = |_Entries: &[Hosted::Cache::Entry::Entry]| {
			Hosted::Cache::Collect::Content::default()
		};

		let Content_Ref: &dyn Fn(
			&[Hosted::Cache::Entry::Entry],
		) -> Hosted::Cache::Collect::Content = &Content;

		let Report = Hosted::Cache::Collect::Run(
			&Manager,
			Hosted::Cache::Collect::Options {
				Label: "stage-cache",

				Keep: Some(&Second),

				Dead: None,

				Content: Content_Ref,

				Sweep_Objects: true,

				Sweep_Trees: false,
			},
		);

		assert_eq!(Report.Evicted, 1);

		assert_eq!(Report.Snapshot.Entries, 1);

		let Rows = super::Cache_Layout_Rows(&Root);

		let Stage_Row = Rows
			.iter()
			.find(|Each| Each.Kind == "stage-cache")
			.expect("stage row");

		assert!(Stage_Row.Present);

		assert_eq!(Stage_Row.Entries, 1);

		assert_eq!(Stage_Row.Collects, 1);

		assert_eq!(Stage_Row.Last_Evicted, 1);

		assert_eq!(
			Stage_Row.Limits_Prefix.as_deref(),
			Some("LAND_STAGE_CACHE")
		);

		let Built = Build(&Sample { Cache_Layout: Rows, ..Default::default() });

		assert_eq!(
			Built.Cache_Layout.len(),
			Hosted::Cache::Layout::All().len()
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn Cache_Layout_Rows_Pin_Owner_Specific_Gc_Exceptions() {
		let Root = std::env::temp_dir().join(format!(
			"land-performance-cache-exceptions-{}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch root");

		std::fs::write(Root.join("Cargo.toml"), "[workspace]\n")
			.expect("manifest");

		for (Kind, Name) in [
			(Hosted::Cache::Layout::Kind::Scan, "scan-entry"),
			(Hosted::Cache::Layout::Kind::Rest_Test_Compile, "rest-test-entry"),
		] {
			let Directory = Hosted::Cache::Layout::Directory(&Root, Kind);

			let Manager = Hosted::Cache::Manager::Manager::New(
				&Directory,
				Hosted::Cache::Policy::CachePolicyRow::Persistent(),
			);

			let Key = Hosted::Cache::Key::Key::Of(
				"exception-test",
				Name,
				"producer",
				"source",
			)
			.expect("key");

			Manager.Write(&Key, &serde_json::json!({ "n":1 })).expect("entry");
		}

		let Fact = Hosted::Cache::Layout::Directory(
			&Root,
			Hosted::Cache::Layout::Kind::Fact,
		);

		std::fs::create_dir_all(&Fact).expect("fact directory");

		std::fs::write(Fact.join("records.redb"), b"redb").expect("fact store");

		let Rows = super::Cache_Layout_Rows(&Root);

		let Find = |Kind: &str| {
			Rows.iter()
				.find(|Each| Each.Kind == Kind)
				.expect("cache layout row")
		};

		let Scan_Row = Find("scan-cache");

		assert!(Scan_Row.Present);

		assert_eq!(Scan_Row.Entries, 1);

		assert_eq!(Scan_Row.Collects, 0);

		let Rest_Row = Find("rest-test-compile");

		assert!(Rest_Row.Present);

		assert_eq!(Rest_Row.Entries, 1);

		assert_eq!(Rest_Row.Collects, 0);

		let Fact_Row = Find("fact-cache");

		assert!(Fact_Row.Present);

		assert_eq!(Fact_Row.Entries, 0);

		assert_eq!(Fact_Row.Collects, 0);

		assert!(Fact_Row.Other >= 1);

		assert!(Fact_Row.Total_Bytes >= 4);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn Bypass_Clear_Removes_Verification_And_Package_Prune_Without_Test_Selection()
	 {
		let mut Sample = Sample {
			Verification_Prune: Some(
				crate::Validate::Incremental::Prune_Report {
					Scanned: 2,

					Kept: 1,

					Pruned: 1,

					..Default::default()
				},
			),

			Package_Prune: Some(crate::Build::Package::Cache::Prune_Report {
				Scanned: 3,

				Kept: 1,

				Pruned: 2,

				..Default::default()
			}),

			..Default::default()
		};

		assert!(Sample.Test.is_none());

		super::Clear_Bypass_Prune(&mut Sample);

		assert!(Sample.Verification_Prune.is_none());

		assert!(Sample.Package_Prune.is_none());
	}

	#[test]
	fn Release_Test_Selection_Clears_Process_Last_Prune_Context() {
		let Prune = crate::Validate::Incremental::Prune_Report {
			Scanned: 2,

			Kept: 1,

			Pruned: 1,

			..Default::default()
		};

		let mut Release = Sample {
			Verification_Prune: Some(Prune.clone()),

			Package_Prune: Some(crate::Build::Package::Cache::Prune_Report {
				Scanned: 3,
				Kept: 1,
				Pruned: 2,
				..Default::default()
			}),

			Test: Some(super::Test_Selection {
				Release: true,
				Full: true,
				..Default::default()
			}),

			..Default::default()
		};

		super::Clear_Release_Prune(&mut Release);

		assert!(Release.Verification_Prune.is_none());

		assert!(Release.Package_Prune.is_none());

		let mut Full = Sample {
			Verification_Prune: Some(Prune.clone()),

			Package_Prune: Some(crate::Build::Package::Cache::Prune_Report {
				Scanned: 3,

				Kept: 1,

				Pruned: 2,

				..Default::default()
			}),

			Test: Some(super::Test_Selection {
				Full: true,
				Release: false,
				..Default::default()
			}),

			..Default::default()
		};

		super::Clear_Release_Prune(&mut Full);

		assert!(Full.Verification_Prune.is_none());

		assert!(Full.Package_Prune.is_none());

		let mut Selected = Sample {
			Verification_Prune: Some(Prune.clone()),

			Package_Prune: Some(crate::Build::Package::Cache::Prune_Report {
				Scanned: 3,
				Kept: 1,
				Pruned: 2,
				..Default::default()
			}),

			Test: Some(super::Test_Selection::default()),

			..Default::default()
		};

		super::Clear_Release_Prune(&mut Selected);

		assert_eq!(Selected.Verification_Prune.as_ref(), Some(&Prune));

		assert!(Selected.Package_Prune.is_some());

		let mut Trace = Sample {
			Verification_Prune: Some(Prune),

			Package_Prune: Some(crate::Build::Package::Cache::Prune_Report {
				Scanned: 3,
				Kept: 1,
				Pruned: 2,
				..Default::default()
			}),

			..Default::default()
		};

		super::Clear_Release_Prune(&mut Trace);

		assert!(Trace.Verification_Prune.is_some());

		assert!(Trace.Package_Prune.is_some());
	}

	#[test]
	fn Cache_Row_Projects_Expiry_Refusals_And_Corruption() {
		let Report = Build(&Sample {
			Cache: Some(Hosted::Cache::Metrics::Snapshot {
				Hits: 4,
				Misses: 2,
				Repairs: 1,
				Skips: 1,
				Writes: 3,
				Evicted: 5,
				Expired: 2,
				Corrupt: 1,
				Corrupt_Removed: 3,
				Temps: 2,
				Objects: 1,
				Leased_Refused: 4,
				Locked_Refused: 5,
				Pruned: 8,
				..Default::default()
			}),

			..Default::default()
		});

		let Cache = Report.Cache.as_ref().expect("cache row");

		assert_eq!(Cache.Hits, 4);

		assert_eq!(Cache.Evicted, 5);

		assert_eq!(Cache.Expired, 2);

		assert_eq!(Cache.Corrupt, 1);

		assert_eq!(Cache.Corrupt_Removed, 3);

		assert_eq!(Cache.Leased_Refused, 4);

		assert_eq!(Cache.Locked_Refused, 5);

		assert_eq!(Cache.Pruned, 8);

		assert_eq!(super::Budget::Value(&Report, "cache.evicted"), Some(5));

		assert_eq!(super::Budget::Value(&Report, "cache.corrupt"), Some(4));

		assert_eq!(super::Budget::Value(&Report, "cache.gc-pruned"), Some(8));

		let Lines = Render_JSONL(&Report);

		assert!(Lines.lines().any(|Each| {
			Each.contains("\"kind\":\"cache\"")
				&& Each.contains("\"Expired\":2")
				&& Each.contains("\"Leased_Refused\":4")
				&& Each.contains("\"Locked_Refused\":5")
				&& Each.contains("\"Corrupt_Removed\":3")
		}));

		let JSON = Render_JSON(&Report);

		assert!(JSON.contains("\"Expired\": 2"));

		assert!(JSON.contains("\"Leased_Refused\": 4"));
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Common::Notice::ContainerCount;
