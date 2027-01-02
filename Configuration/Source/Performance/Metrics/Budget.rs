//! # Performance::Metrics::Budget: portable relative budgets over unified cache and regeneration metrics
//!
//! ## Contract
//!
//! - `Row`: one closed budget row (`ID`, `Title`, `Unit`,
//!   `Regression_Basis_Points`, `Improvement_Basis_Points`); every threshold is
//!   relative basis points, never an absolute time, byte or count ceiling.
//! - `Rows()`: the one budget table covering cache effectiveness, why-rebuilt
//!   reasons, stage timings/failures, fact scan deltas, Gate/Validate selection
//!   savings and Impact closure counts, test suite cache misses/uncached
//!   runs/failed reruns/rebuild wall time/executed suites and shard-parallel
//!   failures, documentation/package/ gate/validate reuse, package
//!   prune/invalidation snapshots, execution lane pressure, compaction
//!   decisions and build fan-out. A row whose telemetry is absent is
//!   `Incomparable`, never a regression.
//! - `Validate()`: structural findings for empty/duplicate IDs, empty titles or
//!   units and non-positive tolerances.
//! - `Measure(&Report) -> BBTreeMap<String, u64>`: extracts every metric whose
//!   source telemetry is present in the report; a missing optional owner
//!   (cache/fact scan/selection/execution) or an empty stage trace contributes
//!   no value and stays `Incomparable`, never a regression.
//! - `Evaluate(&Report, &Baseline) -> Vec<Result_Row>`: compares each measured
//!   value with the baseline through `Hosted::Stage::Budget::Policy::Evaluate`
//!   (single paired value, one sample each); absent baseline or measured values
//!   yield `Evaluation: None`.
//! - `Check(&Report, &Baseline) -> Result<(), String>`: fails only when a row
//!   is `Regressed`, naming the metric, baseline, measured, ratio and
//!   tolerance.
//! - `Evaluate_JSON(&Report, &Baseline) -> serde_json::Value` /
//!   `Evaluate_JSONL(&Report, &Baseline) -> String`: additive deterministic
//!   budget-verdict exports (`Land.PerformanceBudgetVerdicts/1`); JSON carries
//!   `rows` in `Rows()` order (`id`, `unit`, `baseline`, `measured` and
//!   `evaluation` when present) plus a verdict `summary` (`rows`, `evaluated`,
//!   `comparable`, `improved`, `within`, `regressed`, `incomparable`), and
//!   JSONL emits one `kind=budget` line per row through the shared
//!   `Performance::Metrics::Render::Line::Fn`. Rows without telemetry keep
//!   `evaluation: null` and count as `incomparable`, never a regression;
//!   `Evaluate`/`Check` behavior and text output are unchanged.
//! - `MUST` reuse `Hosted::Stage::Budget` for every comparison; no second
//!   threshold table or host-specific claim.
//!
//! ## Limits
//!
//! - Metrics are cost-like (lower is better): counts, wall milliseconds, bytes
//!   and basis-point ratios, so growth is a regression. Hit counts are
//!   expressed through their complementary miss/executed counts.
//! - A zero baseline is `Incomparable` under the shared policy; record a
//!   non-zero baseline before relying on a row as a regression guard.

/// One relative budget row over a unified metrics value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
	/// Stable budget identifier (`cache.miss-basis-points`,
	/// `stage.miss-count`, ...).
	pub ID: &'static str,

	/// Short human-readable title.
	pub Title: &'static str,

	/// Value unit (`basis-points`, `runs`, `milliseconds`, `bytes`,
	/// `entries`).
	pub Unit: &'static str,

	/// Relative growth above baseline that counts as a regression, in basis
	/// points.
	pub Regression_Basis_Points: u32,

	/// Relative decline below baseline that counts as an improvement, in basis
	/// points.
	pub Improvement_Basis_Points: u32,
}

/// One evaluated budget row.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Result_Row {
	/// Budget identifier.
	pub ID: String,

	/// Value unit.
	pub Unit: String,

	/// Baseline value, when both reports carried the source telemetry.
	pub Baseline: Option<u64>,

	/// Measured value, when both reports carried the source telemetry.
	pub Measured: Option<u64>,

	/// Relative evaluation through `Hosted::Stage::Budget::Policy::Evaluate`.
	pub Evaluation: Option<Hosted::Stage::Budget::Evaluation>,
}

/// The one relative metrics budget table.
pub fn Rows() -> &'static [Row] {
	static ROWS: &[Row] = &[
		Row {
			ID: "cache.miss-basis-points",

			Title: "Cache miss and skip share of decisions",

			Unit: "basis-points",

			Regression_Basis_Points: 1_000,

			Improvement_Basis_Points: 1_000,
		},
		Row {
			ID: "cache.evicted",

			Title: "Cache entries evicted",

			Unit: "entries",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "cache.corrupt",

			Title: "Cache corrupt entries observed or removed",

			Unit: "entries",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "cache.gc-pruned",

			Title: "Cache records, temp files and objects removed",

			Unit: "entries",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "cache.gc-objects",

			Title: "Cache content objects removed",

			Unit: "objects",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "cache.gc-temps",

			Title: "Cache temporary files removed",

			Unit: "files",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "cache.compaction-reclaimed-bytes",

			Title: "Compaction bytes reclaimed",

			Unit: "bytes",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "cache.garbage-removed",

			Title: "Sharded fact-cache garbage-collected records",

			Unit: "records",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "cache.corruption-isolated",

			Title: "Shard corruption errors isolated",

			Unit: "errors",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "cache.layout-bytes",

			Title: "Shared cache layout bytes on disk",

			Unit: "bytes",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "cache.layout-entries",

			Title: "Shared cache layout entries on disk",

			Unit: "entries",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "cache.layout-objects",

			Title: "Shared cache layout content objects on disk",

			Unit: "objects",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "cache.layout-collects",

			Title: "Shared cache layout collection passes recorded",

			Unit: "collects",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "cache.layout-corrupt-removed",

			Title: "Shared cache layout corrupt entries removed by last collection",

			Unit: "entries",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "cache.why.cold",

			Title: "Stage runs rebuilt from cold",

			Unit: "runs",

			Regression_Basis_Points: 1_000,

			Improvement_Basis_Points: 1_000,
		},
		Row {
			ID: "cache.why.input-changed",

			Title: "Stage runs rebuilt on input change",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "cache.why.output-missing",

			Title: "Stage runs rebuilt on missing output",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "cache.why.output-changed",

			Title: "Stage runs rebuilt on changed output",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "cache.why.generator-changed",

			Title: "Stage runs rebuilt on generator change",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "cache.why.configuration-changed",

			Title: "Stage runs rebuilt on configuration change",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "stage.miss-count",

			Title: "Stage cache misses",

			Unit: "runs",

			Regression_Basis_Points: 1_000,

			Improvement_Basis_Points: 1_000,
		},
		Row {
			ID: "stage.repair-count",

			Title: "Stage cache repairs",

			Unit: "runs",

			Regression_Basis_Points: 1_000,

			Improvement_Basis_Points: 1_000,
		},
		Row {
			ID: "stage.rebuild-wall-millis",

			Title: "Wall time of non-hit stage runs",

			Unit: "milliseconds",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "stage.failed-count",

			Title: "Failed stage runs",

			Unit: "runs",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "fact.index-misses",

			Title: "Fact scan per-file index misses",

			Unit: "files",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "fact.cache-errors",

			Title: "Fact scan cache errors",

			Unit: "errors",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "fact.bytes-read",

			Title: "Fact scan bytes read from disk",

			Unit: "bytes",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "fact.garbage-collected",

			Title: "Fact scan garbage-collected cache records",

			Unit: "records",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "scan.file-misses",

			Title: "Shared scanner file-digest cache misses",

			Unit: "files",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "scan.text-misses",

			Title: "Shared scanner text cache misses",

			Unit: "files",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "scan.parsed-misses",

			Title: "Shared scanner parsed-metadata cache misses",

			Unit: "files",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "scan.parsed-errors",

			Title: "Shared scanner parsed-metadata errors",

			Unit: "errors",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "scan.directory-misses",

			Title: "Shared scanner directory cache misses",

			Unit: "directories",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "scan.directory-errors",

			Title: "Shared scanner directory cache errors",

			Unit: "errors",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "scan.gc-runs",

			Title: "Shared scanner stale-cache collection passes",

			Unit: "runs",

			Regression_Basis_Points: 1_000,

			Improvement_Basis_Points: 1_000,
		},
		Row {
			ID: "scan.gc-removed",

			Title: "Shared scanner stale cache records evicted",

			Unit: "records",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "scan.gc-errors",

			Title: "Shared scanner stale-cache collection errors",

			Unit: "errors",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "selection.selected-total",

			Title: "Selected verification checks",

			Unit: "checks",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "selection.outcome-executed",

			Title: "Gate and Validate outcomes executed without a cached pass",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "selection.impact-total",

			Title: "Impact closure owners, families, producers, artifacts, stages, shards and cross edges",

			Unit: "entries",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "selection.impact-owners",

			Title: "Impact closure owners",

			Unit: "owners",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "selection.impact-fact-families",

			Title: "Impact closure fact families",

			Unit: "families",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "selection.impact-producers",

			Title: "Impact closure producers",

			Unit: "producers",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "selection.impact-artifacts",

			Title: "Impact closure artifacts",

			Unit: "artifacts",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "selection.impact-stages",

			Title: "Impact closure stages",

			Unit: "stages",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "selection.impact-shards",

			Title: "Impact closure shards",

			Unit: "shards",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "selection.impact-cross-owner",

			Title: "Impact closure cross-owner invalidation edges",

			Unit: "edges",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "selection.impact-cross-shard",

			Title: "Impact closure cross-shard invalidation edges",

			Unit: "edges",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "test.miss-count",

			Title: "Test suite cache misses",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "test.uncached-count",

			Title: "Test suite runs executed uncached",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "test.failed-reruns",

			Title: "Failed test suite runs that always rerun",

			Unit: "runs",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "test.rebuild-wall-millis",

			Title: "Wall time of non-hit test suite runs",

			Unit: "milliseconds",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "test.executed-count",

			Title: "Test suites executed without a cached pass",

			Unit: "suites",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "shard.failed-count",

			Title: "Failed shard-parallel test suite runs",

			Unit: "runs",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "scenario.miss-count",

			Title: "Scenario runner cache misses",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "scenario.uncached-count",

			Title: "Scenario runner runs executed uncached",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "scenario.failed-reruns",

			Title: "Failed scenario runs that always rerun",

			Unit: "runs",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "verification.prune-pruned",

			Title: "Verification cache entries pruned",

			Unit: "entries",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "verification.prune-corrupt",

			Title: "Verification cache corrupt entries healed",

			Unit: "entries",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "verification.prune-failed",

			Title: "Verification cache prune evictions refused or failed",

			Unit: "entries",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "verification.prune-reclaimed-bytes",

			Title: "Verification cache bytes reclaimed",

			Unit: "bytes",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "verification.invalidated",

			Title: "Verification outcomes invalidated by cross-owner changes",

			Unit: "entries",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "reuse.documentation-misses",

			Title: "Rustdoc tree cache misses",

			Unit: "trees",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "reuse.package-misses",

			Title: "Package copy cache misses",

			Unit: "stages",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "reuse.gate-misses",

			Title: "Gate outcome cache misses",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "reuse.validate-misses",

			Title: "Validate outcome cache misses",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "documentation.template-card-misses",

			Title: "Template card cache misses",

			Unit: "cards",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "documentation.manual-page-misses",

			Title: "Manual page cache misses",

			Unit: "pages",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "documentation.coverage-matrix-misses",

			Title: "Coverage matrix Fix cache misses",

			Unit: "runs",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "documentation.publish-failures",

			Title: "Documentation publish, cross-tree and docs verification failures",

			Unit: "failures",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "documentation.gc-runs",

			Title: "Rustdoc cache garbage collection passes",

			Unit: "runs",

			Regression_Basis_Points: 1_000,

			Improvement_Basis_Points: 1_000,
		},
		Row {
			ID: "documentation.gc-pruned",

			Title: "Rustdoc crate and shared metadata cache markers pruned",

			Unit: "markers",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "documentation.publish-gc-pruned",

			Title: "Documentation publish manifests pruned",

			Unit: "manifests",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "documentation.publish-repairs",

			Title: "Documentation publish trees repaired",

			Unit: "trees",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "package.copy-misses",

			Title: "Package copy cache misses",

			Unit: "stages",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "package.stage-misses",

			Title: "Package stage cache misses",

			Unit: "stages",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "package.copied-files",

			Title: "Package files copied on restage",

			Unit: "files",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "package.copied-bytes",

			Title: "Package bytes copied on restage",

			Unit: "bytes",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "package.copy-wall-millis",

			Title: "Wall time of package copy materialization",

			Unit: "milliseconds",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "package.stage-wall-millis",

			Title: "Wall time of package stage",

			Unit: "milliseconds",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "package.prune-pruned",

			Title: "Package cache entries pruned",

			Unit: "entries",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "package.prune-corrupt",

			Title: "Package cache corrupt entries healed",

			Unit: "entries",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "package.prune-failed",

			Title: "Package cache prune evictions refused or failed",

			Unit: "entries",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "package.prune-reclaimed-bytes",

			Title: "Package cache bytes reclaimed",

			Unit: "bytes",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "package.prune-invalidated",

			Title: "Package cache entries invalidated by cross-owner changes",

			Unit: "entries",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "execution.rejected",

			Title: "Execution lane admissions rejected",

			Unit: "tasks",

			Regression_Basis_Points: 2_000,

			Improvement_Basis_Points: 2_000,
		},
		Row {
			ID: "execution.panicked-dropped",

			Title: "Execution tasks panicked or dropped",

			Unit: "tasks",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "compaction.no-progress",

			Title: "Compaction attempts with no progress",

			Unit: "attempts",

			Regression_Basis_Points: 1_500,

			Improvement_Basis_Points: 1_500,
		},
		Row {
			ID: "compaction.failed",

			Title: "Failed compactions",

			Unit: "attempts",

			Regression_Basis_Points: 500,

			Improvement_Basis_Points: 500,
		},
		Row {
			ID: "fanout.owners",

			Title: "Distinct owners in the stage trace",

			Unit: "owners",

			Regression_Basis_Points: 1_000,

			Improvement_Basis_Points: 1_000,
		},
		Row {
			ID: "fanout.stages",

			Title: "Distinct stages in the stage trace",

			Unit: "stages",

			Regression_Basis_Points: 1_000,

			Improvement_Basis_Points: 1_000,
		},
	];

	ROWS
}

/// Structural findings of the budget table.
pub fn Validate() -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

	let mut Seen: BBTreeMap<&str, ()> = BBTreeMap::new();

	for Row in Rows() {
		if Row.ID.is_empty() {
			Findings.push(String::from("empty budget id"));
		}

		if Seen.insert(Row.ID, ()).is_some() {
			Findings.push(format!("duplicate budget id `{}`", Row.ID));
		}

		if Row.Title.is_empty() || Row.Unit.is_empty() {
			Findings.push(format!(
				"budget `{}` has an empty title or unit",
				Row.ID
			));
		}

		if Row.Regression_Basis_Points == 0 || Row.Improvement_Basis_Points == 0
		{
			Findings.push(format!(
				"budget `{}` has a non-relative zero tolerance",
				Row.ID
			));
		}
	}

	Findings
}

fn Stage_Sum(
	Report: &crate::Performance::Metrics::Report::Row::Struct,

	Select: impl Fn(&crate::Performance::Metrics::Stage::Row::Struct) -> u64,
) -> Option<u64> {
	if Report.Stages.is_empty() {
		return None;
	}

	Some(Report.Stages.iter().map(|Each| Select(Each)).sum())
}

fn Stage_Prefix_Misses(Report: &crate::Performance::Metrics::Report::Row::Struct, Prefix: &str) -> Option<u64> {
	if Report.Stages.is_empty() {
		return None;
	}

	Some(
		Report
			.Stages
			.iter()
			.filter(|Each| Each.Stage.starts_with(Prefix))
			.map(|Each| Each.Misses)
			.sum(),
	)
}

fn Why_Count(Report: &crate::Performance::Metrics::Report::Row::Struct, Reason: &str) -> Option<u64> {
	if Report.Stages.is_empty() {
		return None;
	}

	Some(
		Report
			.Stages
			.iter()
			.flat_map(|Each| Each.Why.iter())
			.filter(|Each| Each.Reason == Reason)
			.map(|Each| Each.Count)
			.sum(),
	)
}

/// Sum one field across the measured shared cache layout rows; an empty
/// layout table has no telemetry and stays `Incomparable`.
fn Layout_Sum(
	Report: &crate::Performance::Metrics::Report::Row::Struct,

	Value: impl Fn(&crate::Performance::Metrics::Cache::Layout::Struct) -> u64,
) -> Option<u64> {
	if Report.Cache_Layout.is_empty() {
		return None;
	}

	Some(Report.Cache_Layout.iter().map(Value).sum())
}

/// The measured value of one budget ID, when its source telemetry is present.
pub fn Value(Report: &crate::Performance::Metrics::Report::Row::Struct, ID: &str) -> Option<u64> {
	match ID {
		"cache.miss-basis-points" => {
			let Cache = Report.Cache.as_ref()?;

			let Missed = (Cache.Misses as u128) + (Cache.Skips as u128);

			let Total = (Cache.Hits as u128) + (Cache.Repairs as u128) + Missed;

			if Total == 0 {
				return Some(0);
			}

			Some((Missed * 10_000 / Total) as u64)
		},

		"cache.evicted" => Some(Report.Cache.as_ref()?.Evicted),

		"cache.corrupt" => {
			let Cache = Report.Cache.as_ref()?;

			Some(Cache.Corrupt + Cache.Corrupt_Removed)
		},

		"cache.gc-pruned" => Some(Report.Cache.as_ref()?.Pruned),

		"cache.gc-objects" => Some(Report.Cache.as_ref()?.Objects),

		"cache.gc-temps" => Some(Report.Cache.as_ref()?.Temps),

		"cache.compaction-reclaimed-bytes" => {
			Some(Report.Cache.as_ref()?.Compaction_Reclaimed_Bytes)
		},

		"cache.garbage-removed" => Some(Report.Cache.as_ref()?.Garbage_Removed),

		"cache.corruption-isolated" => {
			Some(Report.Cache.as_ref()?.Corruption_Isolated)
		},

		"cache.layout-bytes" => Layout_Sum(Report, |Each| Each.Total_Bytes),

		"cache.layout-entries" => Layout_Sum(Report, |Each| Each.Entries),

		"cache.layout-objects" => Layout_Sum(Report, |Each| Each.Objects),

		"cache.layout-collects" => Layout_Sum(Report, |Each| Each.Collects),

		"cache.layout-corrupt-removed" => {
			Layout_Sum(Report, |Each| Each.Last_Corrupt_Removed)
		},

		"cache.why.cold" => Why_Count(Report, "cold"),

		"cache.why.input-changed" => Why_Count(Report, "input-changed"),

		"cache.why.output-missing" => Why_Count(Report, "output-missing"),

		"cache.why.output-changed" => Why_Count(Report, "output-changed"),

		"cache.why.generator-changed" => Why_Count(Report, "generator-changed"),

		"cache.why.configuration-changed" => {
			Why_Count(Report, "configuration-changed")
		},

		"stage.miss-count" => Stage_Sum(Report, |Each| Each.Misses),

		"stage.repair-count" => Stage_Sum(Report, |Each| Each.Repairs),

		"stage.rebuild-wall-millis" => {
			Stage_Sum(Report, |Each| Each.Rebuild_Wall_Millis)
		},

		"stage.failed-count" => Stage_Sum(Report, |Each| Each.Failed),

		"fact.index-misses" => {
			Some(Report.Fact_Scan.as_ref()?.Index_Misses as u64)
		},

		"fact.cache-errors" => {
			Some(Report.Fact_Scan.as_ref()?.Cache_Errors as u64)
		},

		"fact.bytes-read" => Some(Report.Fact_Scan.as_ref()?.Bytes_Read),

		"fact.garbage-collected" => {
			Some(Report.Fact_Scan.as_ref()?.Garbage_Collected as u64)
		},

		"scan.file-misses" => Some(Report.Scan.as_ref()?.File_Misses),

		"scan.text-misses" => Some(Report.Scan.as_ref()?.Text_Misses),

		"scan.parsed-misses" => Some(Report.Scan.as_ref()?.Parsed_Misses),

		"scan.parsed-errors" => Some(Report.Scan.as_ref()?.Parsed_Errors),

		"scan.directory-misses" => Some(Report.Scan.as_ref()?.Directory_Misses),

		"scan.directory-errors" => Some(Report.Scan.as_ref()?.Directory_Errors),

		"scan.gc-runs" => Some(Report.Scan.as_ref()?.Gc_Runs),

		"scan.gc-removed" => Some(Report.Scan.as_ref()?.Gc_Removed),

		"scan.gc-errors" => Some(Report.Scan.as_ref()?.Gc_Errors),

		"selection.selected-total" => {
			Some(Report.Selection.as_ref()?.Selection.Selected_Total as u64)
		},

		"selection.outcome-executed" => {
			Some(Report.Selection.as_ref()?.Outcome_Executed)
		},

		"selection.impact-total" => {
			Some(
				Report
					.Selection
					.as_ref()?
					.Selection
					.Impact
					.as_ref()?
					.Total
					.Value(),
			)
		},

		"selection.impact-owners" => {
			Some(
				Report
					.Selection
					.as_ref()?
					.Selection
					.Impact
					.as_ref()?
					.Owners
					.Value(),
			)
		},

		"selection.impact-fact-families" => {
			Some(
				Report
					.Selection
					.as_ref()?
					.Selection
					.Impact
					.as_ref()?
					.Fact_Families
					.Value(),
			)
		},

		"selection.impact-producers" => {
			Some(
				Report
					.Selection
					.as_ref()?
					.Selection
					.Impact
					.as_ref()?
					.Producers
					.Value(),
			)
		},

		"selection.impact-artifacts" => {
			Some(
				Report
					.Selection
					.as_ref()?
					.Selection
					.Impact
					.as_ref()?
					.Artifacts
					.Value(),
			)
		},

		"selection.impact-stages" => {
			Some(
				Report
					.Selection
					.as_ref()?
					.Selection
					.Impact
					.as_ref()?
					.Stages
					.Value(),
			)
		},

		"selection.impact-shards" => {
			Some(
				Report
					.Selection
					.as_ref()?
					.Selection
					.Impact
					.as_ref()?
					.Shards
					.Value(),
			)
		},

		"selection.impact-cross-owner" => {
			Some(
				Report
					.Selection
					.as_ref()?
					.Selection
					.Impact
					.as_ref()?
					.Cross_Owner
					.Value(),
			)
		},

		"selection.impact-cross-shard" => {
			Some(
				Report
					.Selection
					.as_ref()?
					.Selection
					.Impact
					.as_ref()?
					.Cross_Shard
					.Value(),
			)
		},

		"test.miss-count" => {
			let Verification = Report.Verification.as_ref()?;

			if Verification.Test_Runs == 0 {
				return None;
			}

			Some(Verification.Test_Misses)
		},

		"test.uncached-count" => {
			let Verification = Report.Verification.as_ref()?;

			if Verification.Test_Runs == 0 {
				return None;
			}

			Some(Verification.Test_Uncached)
		},

		"test.failed-reruns" => {
			let Verification = Report.Verification.as_ref()?;

			if Verification.Test_Runs == 0 {
				return None;
			}

			Some(Verification.Test_Failed)
		},

		"test.rebuild-wall-millis" => {
			let Verification = Report.Verification.as_ref()?;

			if Verification.Test_Runs == 0 {
				return None;
			}

			Some(Verification.Test_Rebuild_Wall_Millis)
		},

		"test.executed-count" => {
			Some(Report.Verification.as_ref()?.Test.as_ref()?.Executed)
		},

		"shard.failed-count" => {
			let Verification = Report.Verification.as_ref()?;

			if Verification.Shard_Runs == 0 {
				return None;
			}

			Some(Verification.Shard_Failed)
		},

		"scenario.miss-count" => {
			let Verification = Report.Verification.as_ref()?;

			if Verification.Scenario_Runs == 0 {
				return None;
			}

			Some(Verification.Scenario_Misses)
		},

		"scenario.uncached-count" => {
			let Verification = Report.Verification.as_ref()?;

			if Verification.Scenario_Runs == 0 {
				return None;
			}

			Some(Verification.Scenario_Uncached)
		},

		"scenario.failed-reruns" => {
			let Verification = Report.Verification.as_ref()?;

			if Verification.Scenario_Runs == 0 {
				return None;
			}

			Some(Verification.Scenario_Failed)
		},

		"verification.prune-pruned" => {
			Some(Report.Verification_Prune.as_ref()?.Pruned)
		},

		"verification.prune-corrupt" => {
			Some(Report.Verification_Prune.as_ref()?.Corrupt)
		},

		"verification.prune-failed" => {
			Some(Report.Verification_Prune.as_ref()?.Failed)
		},

		"verification.prune-reclaimed-bytes" => {
			Some(Report.Verification_Prune.as_ref()?.Reclaimed_Bytes)
		},

		"verification.invalidated" => {
			Some(Report.Verification_Prune.as_ref()?.Invalidated)
		},

		"reuse.documentation-misses" => {
			Stage_Prefix_Misses(Report, "Maintain.Documentation")
		},

		"reuse.package-misses" => {
			match Report.Package.as_ref() {
				Some(Package) => {
					Some(Package.Copy_Misses + Package.Stage_Misses)
				},

				None => Stage_Prefix_Misses(Report, "Maintain.Package"),
			}
		},

		"reuse.gate-misses" => Stage_Prefix_Misses(Report, "Maintain.Gate"),

		"reuse.validate-misses" => {
			Stage_Prefix_Misses(Report, "Maintain.Validate")
		},

		"documentation.template-card-misses" => {
			Some(Report.Documentation.as_ref()?.Template_Card_Misses)
		},

		"documentation.manual-page-misses" => {
			Some(Report.Documentation.as_ref()?.Manual_Page_Misses)
		},

		"documentation.coverage-matrix-misses" => {
			Some(Report.Documentation.as_ref()?.Coverage_Matrix_Fix_Misses)
		},

		"documentation.publish-failures" => {
			Some(Report.Documentation.as_ref()?.Publish_Failures)
		},

		"documentation.gc-runs" => {
			Some(Report.Documentation.as_ref()?.Documentation_Gc_Runs)
		},

		"documentation.gc-pruned" => {
			Some(Report.Documentation.as_ref()?.Documentation_Gc_Pruned)
		},

		"documentation.publish-gc-pruned" => {
			Some(Report.Documentation.as_ref()?.Publish_Gc_Pruned)
		},

		"documentation.publish-repairs" => {
			Some(Report.Documentation.as_ref()?.Publish_Repairs)
		},

		"package.copy-misses" => Some(Report.Package.as_ref()?.Copy_Misses),

		"package.stage-misses" => Some(Report.Package.as_ref()?.Stage_Misses),

		"package.copied-files" => Some(Report.Package.as_ref()?.Copied),

		"package.copied-bytes" => Some(Report.Package.as_ref()?.Copied_Bytes),

		"package.copy-wall-millis" => {
			Some(Report.Package.as_ref()?.Copy_Wall_Millis)
		},

		"package.stage-wall-millis" => {
			Some(Report.Package.as_ref()?.Stage_Wall_Millis)
		},

		"package.prune-pruned" => Some(Report.Package_Prune.as_ref()?.Pruned),

		"package.prune-corrupt" => Some(Report.Package_Prune.as_ref()?.Corrupt),

		"package.prune-failed" => Some(Report.Package_Prune.as_ref()?.Failed),

		"package.prune-reclaimed-bytes" => {
			Some(Report.Package_Prune.as_ref()?.Reclaimed_Bytes)
		},

		"package.prune-invalidated" => {
			Some(Report.Package_Prune.as_ref()?.Invalidated)
		},

		"execution.rejected" => {
			let Execution = Report.Execution.as_ref()?;

			Some(
				Execution.Interactive.Rejected
					+ Execution.Normal.Rejected
					+ Execution.Background.Rejected,
			)
		},

		"execution.panicked-dropped" => {
			let Execution = Report.Execution.as_ref()?;

			let Lanes =
				[Execution.Interactive, Execution.Normal, Execution.Background];

			Some(Lanes.iter().map(|Each| Each.Panicked + Each.Dropped).sum())
		},

		"compaction.no-progress" => {
			Some(Report.Cache.as_ref()?.Compaction_No_Progress)
		},

		"compaction.failed" => Some(Report.Cache.as_ref()?.Compaction_Failed),

		"fanout.owners" => {
			if Report.Stages.is_empty() {
				None
			} else {
				Some(Report.Fanout.Owners as u64)
			}
		},

		"fanout.stages" => {
			if Report.Stages.is_empty() {
				None
			} else {
				Some(Report.Fanout.Stages as u64)
			}
		},

		_ => None,
	}
}

/// Extract every present metric value from one report.
pub fn Measure(Report: &crate::Performance::Metrics::Report::Row::Struct) -> BBTreeMap<String, u64> {
	let mut Out: BBTreeMap<String, u64> = BBTreeMap::new();

	for Row in Rows() {
		if let Some(Value) = Value(Report, Row.ID) {
			Out.insert(Row.ID.to_string(), Value);
		}
	}

	Out
}

/// Evaluate every budget row against a baseline report.
pub fn Evaluate(
	Report: &crate::Performance::Metrics::Report::Row::Struct,

	Baseline: &crate::Performance::Metrics::Report::Row::Struct,
) -> Vec<Result_Row> {
	let Measured = Measure(Report);

	let Base = Measure(Baseline);

	let mut Out: Vec<Result_Row> = Vec::new();

	for Row in Rows() {
		let Base_Value = Base.get(Row.ID).copied();

		let Measured_Value = Measured.get(Row.ID).copied();

		let Evaluation = match (Base_Value, Measured_Value) {
			(Some(Base_Value), Some(Measured_Value)) => {
				Some(
					Hosted::Stage::Budget::Policy::New(
						Row.Regression_Basis_Points,
						Row.Improvement_Basis_Points,
						1,
					)
					.Evaluate(Base_Value, Measured_Value),
				)
			},

			_ => None,
		};

		Out.push(Result_Row {
			ID: Row.ID.to_string(),

			Unit: Row.Unit.to_string(),

			Baseline: Base_Value,

			Measured: Measured_Value,

			Evaluation,
		});
	}

	Out
}

/// Fail only on meaningful relative regressions; summarize every regressed row.
pub fn Check(
	Report: &crate::Performance::Metrics::Report::Row::Struct,

	Baseline: &crate::Performance::Metrics::Report::Row::Struct,
) -> Result<(), String> {
	let Results = Evaluate(Report, Baseline);

	let Regressions: Vec<&Result_Row> = Results
		.iter()
		.filter(|Each| {
			Each.Evaluation
				.as_ref()
				.is_some_and(Hosted::Stage::Budget::Evaluation::Is_Regression)
		})
		.collect();

	if Regressions.is_empty() {
		return Ok(());
	}

	let mut Parts: Vec<String> = Vec::new();

	for Each in Regressions.iter().take(8) {
		let Evaluation =
			Each.Evaluation.as_ref().expect("regressed row has evaluation");

		let Ratio = Evaluation
			.Ratio_Basis_Points
			.map(|Value| format!("{Value}bp"))
			.unwrap_or_else(|| String::from("-bp"));

		Parts.push(format!(
			"{} baseline={} measured={} ratio={} tolerance={}bp",
			Each.ID,
			Evaluation.Baseline,
			Evaluation.Measured,
			Ratio,
			Evaluation.Tolerance_Basis_Points
		));
	}

	let Extra = Regressions.len().saturating_sub(Parts.len());

	let Suffix =
		if Extra > 0 { format!("; +{Extra} more") } else { String::new() };

	Err(format!(
		"performance metrics regression(s): {}{Suffix}",
		Parts.join("; ")
	))
}

/// Schema tag of the additive budget-verdict JSON/JSONL export.
pub const Verdicts_Schema: &str = "Land.PerformanceBudgetVerdicts/1";

fn Evaluation_JSON(
	Evaluation: &Hosted::Stage::Budget::Evaluation,
) -> serde_json::Value {
	serde_json::json!({
		"baseline": Evaluation.Baseline,
		"baseline_samples": Evaluation.Baseline_Samples,
		"delta_basis_points": Evaluation.Delta_Basis_Points,
		"measured": Evaluation.Measured,
		"measured_samples": Evaluation.Measured_Samples,
		"ratio_basis_points": Evaluation.Ratio_Basis_Points,
		"tolerance_basis_points": Evaluation.Tolerance_Basis_Points,
		"verdict": Evaluation.Verdict.As_Str(),
	})
}

fn Row_JSON(Row: &Result_Row) -> serde_json::Value {
	serde_json::json!({
		"baseline": Row.Baseline,
		"evaluation": Row.Evaluation.as_ref().map(Evaluation_JSON),
		"id": Row.ID,
		"measured": Row.Measured,
		"unit": Row.Unit,
	})
}

/// Deterministic additive JSON projection of every budget verdict.
pub fn Evaluate_JSON(
	Report: &crate::Performance::Metrics::Report::Row::Struct,

	Baseline: &crate::Performance::Metrics::Report::Row::Struct,
) -> serde_json::Value {
	let Results = Evaluate(Report, Baseline);

	let mut Improved = 0u64;

	let mut Within = 0u64;

	let mut Regressed = 0u64;

	let mut Incomparable = 0u64;

	let mut Evaluated = 0u64;

	let mut Rows_JSON: Vec<serde_json::Value> =
		Vec::with_capacity(Results.len());

	for Each in &Results {
		match Each.Evaluation.as_ref() {
			Some(Evaluation) => {
				Evaluated += 1;

				match Evaluation.Verdict {
					Hosted::Stage::Budget::Verdict::Improved => Improved += 1,

					Hosted::Stage::Budget::Verdict::Within => Within += 1,

					Hosted::Stage::Budget::Verdict::Regressed => Regressed += 1,

					Hosted::Stage::Budget::Verdict::Incomparable => {
						Incomparable += 1
					},
				}
			},

			None => Incomparable += 1,
		}

		Rows_JSON.push(Row_JSON(Each));
	}

	let Comparable = Improved + Within + Regressed;

	serde_json::json!({
		"rows": Rows_JSON,
		"schema": Verdicts_Schema,
		"summary": {
			"comparable": Comparable,
			"evaluated": Evaluated,
			"improved": Improved,
			"incomparable": Incomparable,
			"regressed": Regressed,
			"rows": Results.len(),
			"within": Within,
		},
	})
}

/// Deterministic additive JSONL projection: one `kind=budget` line per row in
/// `Rows()` order; rows without telemetry keep `evaluation: null`.
pub fn Evaluate_JSONL(
	Report: &crate::Performance::Metrics::Report::Row::Struct,

	Baseline: &crate::Performance::Metrics::Report::Row::Struct,
) -> String {
	let Results = Evaluate(Report, Baseline);

	let mut Out = String::new();

	for Each in &Results {
		if let Some(Line) = crate::Performance::Metrics::Render::Line::Fn("budget", Row_JSON(Each)) {
			Out.push_str(&Line);

			Out.push('\n');
		}
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::{
		Check,
		Evaluate,
		Evaluate_JSON,
		Evaluate_JSONL,
		Rows,
		Validate,
		Value,
		Verdicts_Schema,
	};
	use crate::Performance::Metrics::Build::Fn as Build;
	use crate::Performance::Metrics::Sample::Input::Struct as Sample;

	fn Gate(
		Wall: u64,

		Cache: Hosted::Stage::Cache_Status,
	) -> Hosted::Stage::Record {
		Hosted::Stage::Record {
			Stage: String::from("Maintain.Gate"),

			Owner: String::from(
				"Element/Maintain/Configuration/Source/Gate.rs",
			),

			Timestamp_Millis: 0,

			Wall_Millis: Wall,

			CPU_Millis: None,

			Peak_Memory_Bytes: None,

			Input_Digest: None,

			Output_Digest: None,

			Cache,

			Why_Rebuilt: Hosted::Stage::Why_Rebuilt::Cold,

			Changed: false,

			Success: true,
		}
	}

	#[test]
	fn Rows_Are_Unique_And_Relative() {
		assert!(Validate().is_empty());

		assert!(Rows().iter().all(|Each| {
			Each.Regression_Basis_Points > 0
				&& Each.Improvement_Basis_Points > 0
		}));
	}

	#[test]
	fn Evaluate_Fails_Only_On_Relative_Regression() {
		let Baseline = Build(&Sample {
			Stages: vec![Gate(100, Hosted::Stage::Cache_Status::Miss)],

			..Default::default()
		});

		let Within = Build(&Sample {
			Stages: vec![Gate(110, Hosted::Stage::Cache_Status::Miss)],

			..Default::default()
		});

		let Regressed = Build(&Sample {
			Stages: vec![Gate(200, Hosted::Stage::Cache_Status::Miss)],

			..Default::default()
		});

		assert!(Check(&Within, &Baseline).is_ok());

		let Error = Check(&Regressed, &Baseline).unwrap_err();

		assert!(Error.contains("stage.rebuild-wall-millis"), "{Error}");

		let Results = Evaluate(&Regressed, &Baseline);

		let Row = Results
			.iter()
			.find(|Each| Each.ID == "stage.rebuild-wall-millis")
			.expect("row");

		assert_eq!(Row.Baseline, Some(100));

		assert_eq!(Row.Measured, Some(200));
	}

	#[test]
	fn Missing_Telemetry_Is_Incomparable_Not_Regression() {
		let Empty = Build(&Sample::default());

		assert_eq!(Value(&Empty, "cache.miss-basis-points"), None);

		assert_eq!(Value(&Empty, "fact.index-misses"), None);

		assert_eq!(Value(&Empty, "stage.miss-count"), None);

		assert!(Check(&Empty, &Empty).is_ok());

		assert!(
			Evaluate(&Empty, &Empty)
				.iter()
				.all(|Each| { Each.Evaluation.is_none() })
		);
	}

	#[test]
	fn Measure_Projects_Cache_Fact_Selection_And_Execution() {
		let Sample = Sample {
			Cache: Some(Hosted::Cache::Metrics::Snapshot {
				Hits: 3,
				Misses: 1,
				Evicted: 2,
				..Default::default()
			}),

			Fact_Scan: Some(Hosted::FactScan::Stats::FactScanStatsRow {
				Index_Misses: 4,
				Cache_Errors: 1,
				Bytes_Read: 500,
				..Default::default()
			}),

			Selection: Some(crate::Performance::Metrics::Selection::Counts::Struct {
				Selected_Total: 9,
				..Default::default()
			}),

			Execution: Some(Hosted::Execution::Metrics::Snapshot {
				Normal: Hosted::Execution::Metrics::LaneSnapshot {
					Rejected: 2,
					Panicked: 1,
					..Default::default()
				},

				..Default::default()
			}),

			..Default::default()
		};

		let Report = Build(&Sample);

		assert_eq!(Value(&Report, "cache.miss-basis-points"), Some(2500));

		assert_eq!(Value(&Report, "cache.evicted"), Some(2));

		assert_eq!(Value(&Report, "fact.index-misses"), Some(4));

		assert_eq!(Value(&Report, "fact.bytes-read"), Some(500));

		assert_eq!(Value(&Report, "selection.selected-total"), Some(9));

		assert_eq!(Value(&Report, "execution.rejected"), Some(2));

		assert_eq!(Value(&Report, "execution.panicked-dropped"), Some(1));
	}

	#[test]
	fn Test_And_Verification_Budgets_Are_Relative_And_Incomparable_Without_Telemetry()
	 {
		let Empty = Build(&Sample::default());

		for ID in [
			"test.miss-count",
			"test.uncached-count",
			"test.failed-reruns",
			"test.rebuild-wall-millis",
			"test.executed-count",
			"shard.failed-count",
		] {
			assert_eq!(Value(&Empty, ID), None, "{ID}");
		}

		let Row_Of = |Stage: &str,

		              Owner: &str,

		              Cache: Hosted::Stage::Cache_Status,

		              Why: Hosted::Stage::Why_Rebuilt,

		              Wall: u64| {
			Hosted::Stage::Record {
				Stage: Stage.to_string(),

				Owner: Owner.to_string(),

				Timestamp_Millis: 0,

				Wall_Millis: Wall,

				CPU_Millis: None,

				Peak_Memory_Bytes: None,

				Input_Digest: None,

				Output_Digest: None,

				Cache,

				Why_Rebuilt: Why,

				Changed: false,

				Success: true,
			}
		};

		let Report = Build(&Sample {
			Stages: vec![
				Row_Of(
					"Maintain.Test",
					"Element/Maintain/Configuration/Source/Test/Impact.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Input_Changed,
					20,
				),
				Row_Of(
					"Maintain.Test",
					"Element/Maintain/Configuration/Source/Test/Shard.rs",
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Always_Run,
					30,
				),
			],

			Test: Some(crate::Performance::Metrics::Selection::Test::Struct {
				Executed: 2,

				..Default::default()
			}),

			..Default::default()
		});

		assert_eq!(Value(&Report, "test.miss-count"), Some(1));

		assert_eq!(Value(&Report, "test.uncached-count"), Some(1));

		assert_eq!(Value(&Report, "test.failed-reruns"), Some(0));

		assert_eq!(Value(&Report, "test.rebuild-wall-millis"), Some(50));

		assert_eq!(Value(&Report, "test.executed-count"), Some(2));

		assert_eq!(Value(&Report, "shard.failed-count"), Some(0));

		let Baseline = Build(&Sample {
			Stages: vec![
				Row_Of(
					"Maintain.Test",
					"Element/Maintain/Configuration/Source/Test/Impact.rs",
					Hosted::Stage::Cache_Status::Miss,
					Hosted::Stage::Why_Rebuilt::Input_Changed,
					10,
				),
				Row_Of(
					"Maintain.Test",
					"Element/Maintain/Configuration/Source/Test/Shard.rs",
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Always_Run,
					10,
				),
			],

			Test: Some(crate::Performance::Metrics::Selection::Test::Struct {
				Executed: 1,

				..Default::default()
			}),

			..Default::default()
		});

		let Results = Evaluate(&Report, &Baseline);

		let Row = Results
			.iter()
			.find(|Each| Each.ID == "test.rebuild-wall-millis")
			.expect("row");

		assert_eq!(Row.Baseline, Some(20));

		assert_eq!(Row.Measured, Some(50));

		assert!(
			Row.Evaluation
				.as_ref()
				.is_some_and(Hosted::Stage::Budget::Evaluation::Is_Regression)
		);
	}

	#[test]
	fn Documentation_Budgets_Project_Misses_And_Absent_Telemetry() {
		let Empty = Build(&Sample::default());

		for ID in [
			"documentation.template-card-misses",
			"documentation.manual-page-misses",
			"documentation.coverage-matrix-misses",
			"documentation.publish-failures",
			"documentation.gc-runs",
			"documentation.gc-pruned",
			"documentation.publish-gc-pruned",
			"documentation.publish-repairs",
		] {
			assert_eq!(Value(&Empty, ID), None, "{ID}");
		}

		let Report = Build(&Sample {
			Documentation: Some(::PerformanceDocumentation::Row {
				Template_Card_Misses: 2,
				Manual_Page_Misses: 3,
				Coverage_Matrix_Fix_Misses: 1,
				Publish_Failures: 1,
				Documentation_Gc_Runs: 1,
				Documentation_Gc_Pruned: 2,
				Publish_Gc_Pruned: 3,
				Publish_Repairs: 4,
				..Default::default()
			}),

			..Default::default()
		});

		assert_eq!(
			Value(&Report, "documentation.template-card-misses"),
			Some(2)
		);

		assert_eq!(Value(&Report, "documentation.manual-page-misses"), Some(3));

		assert_eq!(
			Value(&Report, "documentation.coverage-matrix-misses"),
			Some(1)
		);

		assert_eq!(Value(&Report, "documentation.publish-failures"), Some(1));

		assert_eq!(Value(&Report, "documentation.gc-runs"), Some(1));

		assert_eq!(Value(&Report, "documentation.gc-pruned"), Some(2));

		assert_eq!(Value(&Report, "documentation.publish-gc-pruned"), Some(3));

		assert_eq!(Value(&Report, "documentation.publish-repairs"), Some(4));
	}

	#[test]
	fn CacheLayoutAndGcCompactionBudgetsReadReport() {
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

			Cache_Layout: vec![
				crate::Performance::Metrics::Cache::Layout::Struct {
					Kind: String::from("stage-cache"),
					Entries: 2,
					Objects: 1,
					Total_Bytes: 180,
					Collects: 3,
					Last_Corrupt_Removed: 1,
					..Default::default()
				},
				crate::Performance::Metrics::Cache::Layout::Struct {
					Kind: String::from("rest-build-cache"),
					Entries: 1,
					Objects: 2,
					Total_Bytes: 100,
					Collects: 2,
					..Default::default()
				},
			],

			..Default::default()
		});

		assert_eq!(Value(&Report, "cache.gc-pruned"), Some(5));

		assert_eq!(Value(&Report, "cache.gc-objects"), Some(2));

		assert_eq!(Value(&Report, "cache.gc-temps"), Some(3));

		assert_eq!(
			Value(&Report, "cache.compaction-reclaimed-bytes"),
			Some(4096)
		);

		assert_eq!(Value(&Report, "cache.garbage-removed"), Some(4));

		assert_eq!(Value(&Report, "cache.corruption-isolated"), Some(1));

		assert_eq!(Value(&Report, "cache.layout-bytes"), Some(280));

		assert_eq!(Value(&Report, "cache.layout-entries"), Some(3));

		assert_eq!(Value(&Report, "cache.layout-objects"), Some(3));

		assert_eq!(Value(&Report, "cache.layout-collects"), Some(5));

		assert_eq!(Value(&Report, "cache.layout-corrupt-removed"), Some(1));

		let Empty = Build(&Sample::default());

		assert_eq!(Value(&Empty, "cache.layout-bytes"), None);

		assert_eq!(Value(&Empty, "cache.layout-entries"), None);

		assert_eq!(Value(&Empty, "cache.gc-pruned"), None);
	}

	#[test]
	fn CacheLayoutAndGcBudgetsDetectRelativeRegression() {
		let Baseline = Build(&Sample {
			Cache: Some(Hosted::Cache::Metrics::Snapshot {
				Pruned: 1,
				..Default::default()
			}),

			Cache_Layout: vec![crate::Performance::Metrics::Cache::Layout::Struct {
				Kind: String::from("stage-cache"),
				Entries: 1,
				Total_Bytes: 100,
				Collects: 1,
				..Default::default()
			}],

			..Default::default()
		});

		let Regressed = Build(&Sample {
			Cache: Some(Hosted::Cache::Metrics::Snapshot {
				Pruned: 10,
				..Default::default()
			}),

			Cache_Layout: vec![crate::Performance::Metrics::Cache::Layout::Struct {
				Kind: String::from("stage-cache"),
				Entries: 4,
				Total_Bytes: 300,
				Collects: 4,
				..Default::default()
			}],

			..Default::default()
		});

		let Error = Check(&Regressed, &Baseline).unwrap_err();

		for Expected in [
			"cache.gc-pruned",
			"cache.layout-bytes",
			"cache.layout-entries",
			"cache.layout-collects",
		] {
			assert!(
				Error.contains(Expected),
				"missing `{Expected}` in {Error}"
			);
		}

		let Results = Evaluate(&Regressed, &Baseline);

		for ID in [
			"cache.gc-pruned",
			"cache.layout-bytes",
			"cache.layout-entries",
			"cache.layout-collects",
		] {
			let Row = Results.iter().find(|Each| Each.ID == ID).expect("row");

			assert!(
				Row.Evaluation.as_ref().is_some_and(
					Hosted::Stage::Budget::Evaluation::Is_Regression
				),
				"{ID}: {Row:?}"
			);
		}
	}

	fn Row_Of<'a>(
		Rows_JSON: &'a [serde_json::Value],

		ID: &str,
	) -> &'a serde_json::Value {
		Rows_JSON
			.iter()
			.find(|Each| Each["id"] == ID)
			.unwrap_or_else(|| panic!("budget row {ID} missing"))
	}

	#[test]
	fn Evaluate_JSON_And_JSONL_Project_Closure_Prune_Verdicts_Deterministically()
	 {
		let Baseline = Build(&Sample {
			Stages: vec![Gate(100, Hosted::Stage::Cache_Status::Miss)],

			Cache: Some(Hosted::Cache::Metrics::Snapshot {
				Evicted: 10,

				Hits: 3,

				Misses: 1,

				..Default::default()
			}),

			Selection: Some(crate::Performance::Metrics::Selection::Counts::Struct {
				Selected_Total: 4,

				Impact: Some(crate::Performance::Metrics::Selection::Impact::Struct {
					Mode: String::from("selected"),

					Owners: Common::Notice::ContainerCount::New(1),

					Producers: Common::Notice::ContainerCount::New(2),

					Total: Common::Notice::ContainerCount::New(5),

					..Default::default()
				}),

				..Default::default()
			}),

			Verification_Prune: Some(
				crate::Validate::Incremental::Prune_Report {
					Scanned: 10,

					Kept: 6,

					Pruned: 2,

					Corrupt: 1,

					Failed: 0,

					Reclaimed_Bytes: 100,

					Invalidated: 1,

					..Default::default()
				},
			),

			..Default::default()
		});

		let Measured = Build(&Sample {
			Stages: vec![Gate(200, Hosted::Stage::Cache_Status::Miss)],

			Cache: Some(Hosted::Cache::Metrics::Snapshot {
				Evicted: 10,

				Hits: 3,

				Misses: 1,

				..Default::default()
			}),

			Selection: Some(crate::Performance::Metrics::Selection::Counts::Struct {
				Selected_Total: 4,

				Impact: Some(crate::Performance::Metrics::Selection::Impact::Struct {
					Mode: String::from("selected"),

					Owners: Common::Notice::ContainerCount::New(1),

					Producers: Common::Notice::ContainerCount::New(4),

					Total: Common::Notice::ContainerCount::New(5),

					..Default::default()
				}),

				..Default::default()
			}),

			Verification_Prune: Some(
				crate::Validate::Incremental::Prune_Report {
					Scanned: 10,

					Kept: 5,

					Pruned: 4,

					Corrupt: 1,

					Failed: 0,

					Reclaimed_Bytes: 50,

					Invalidated: 2,

					..Default::default()
				},
			),

			..Default::default()
		});

		let Results = Evaluate(&Measured, &Baseline);

		let Json = Evaluate_JSON(&Measured, &Baseline);

		assert_eq!(Json, Evaluate_JSON(&Measured, &Baseline));

		assert_eq!(Json["schema"], Verdicts_Schema);

		assert_eq!(Json["schema"], "Land.PerformanceBudgetVerdicts/1");

		let Rows_JSON = Json["rows"].as_array().expect("rows array");

		assert_eq!(Rows_JSON.len(), Rows().len());

		assert_eq!(Results.len(), Rows().len());

		for (Index, Row) in Rows().iter().enumerate() {
			assert_eq!(Rows_JSON[Index]["id"], Row.ID);

			assert_eq!(Rows_JSON[Index]["unit"], Row.Unit);

			assert_eq!(Rows_JSON[Index]["id"], Results[Index].ID.as_str());

			assert_eq!(Rows_JSON[Index]["unit"], Results[Index].Unit.as_str());
		}

		let Impact = Row_Of(Rows_JSON, "selection.impact-producers");

		assert_eq!(Impact["baseline"], 2);

		assert_eq!(Impact["measured"], 4);

		assert_eq!(Impact["evaluation"]["verdict"], "regressed");

		assert_eq!(Impact["evaluation"]["ratio_basis_points"], 20000);

		assert_eq!(Impact["evaluation"]["delta_basis_points"], 10000);

		assert_eq!(Impact["evaluation"]["tolerance_basis_points"], 2000);

		assert_eq!(Impact["evaluation"]["baseline_samples"], 1);

		assert_eq!(Impact["evaluation"]["measured_samples"], 1);

		let Prune = Row_Of(Rows_JSON, "verification.prune-pruned");

		assert_eq!(Prune["baseline"], 2);

		assert_eq!(Prune["measured"], 4);

		assert_eq!(Prune["evaluation"]["verdict"], "regressed");

		assert_eq!(Prune["evaluation"]["tolerance_basis_points"], 1500);

		let Healed = Row_Of(Rows_JSON, "verification.prune-corrupt");

		assert_eq!(Healed["evaluation"]["verdict"], "within");

		let Reclaimed = Row_Of(Rows_JSON, "verification.prune-reclaimed-bytes");

		assert_eq!(Reclaimed["baseline"], 100);

		assert_eq!(Reclaimed["measured"], 50);

		assert_eq!(Reclaimed["evaluation"]["verdict"], "improved");

		let Invalidated = Row_Of(Rows_JSON, "verification.invalidated");

		assert_eq!(Invalidated["baseline"], 1);

		assert_eq!(Invalidated["measured"], 2);

		assert_eq!(Invalidated["evaluation"]["verdict"], "regressed");

		let Stage = Row_Of(Rows_JSON, "stage.rebuild-wall-millis");

		assert_eq!(Stage["baseline"], 100);

		assert_eq!(Stage["measured"], 200);

		assert_eq!(Stage["evaluation"]["verdict"], "regressed");

		let Evicted = Row_Of(Rows_JSON, "cache.evicted");

		assert_eq!(Evicted["evaluation"]["verdict"], "within");

		let Missing = Row_Of(Rows_JSON, "fact.index-misses");

		assert!(Missing["baseline"].is_null());

		assert!(Missing["measured"].is_null());

		assert!(Missing["evaluation"].is_null());

		let Evaluated =
			Results.iter().filter(|Each| Each.Evaluation.is_some()).count()
				as u64;

		let Comparable = Results
			.iter()
			.filter(|Each| {
				Each.Evaluation.as_ref().is_some_and(|Evaluation| {
					Evaluation.Verdict
						!= Hosted::Stage::Budget::Verdict::Incomparable
				})
			})
			.count() as u64;

		assert_eq!(Json["summary"]["rows"], Rows().len() as u64);

		assert_eq!(Json["summary"]["evaluated"], Evaluated);

		assert_eq!(Json["summary"]["comparable"], Comparable);

		assert_eq!(
			Json["summary"]["incomparable"],
			Rows().len() as u64 - Comparable
		);

		assert_eq!(Json["summary"]["regressed"], 4);

		assert_eq!(Json["summary"]["improved"], 1);

		assert!(Json["summary"]["within"].as_u64().unwrap_or(0) >= 2);

		assert_eq!(
			Json["summary"]["comparable"].as_u64().unwrap_or(0),
			Json["summary"]["improved"].as_u64().unwrap_or(0)
				+ Json["summary"]["within"].as_u64().unwrap_or(0)
				+ Json["summary"]["regressed"].as_u64().unwrap_or(0)
		);

		let Lines = Evaluate_JSONL(&Measured, &Baseline);

		assert_eq!(Lines, Evaluate_JSONL(&Measured, &Baseline));

		assert!(Lines.ends_with('\n'));

		let Parsed: Vec<serde_json::Value> = Lines
			.lines()
			.map(|Each| serde_json::from_str(Each).expect("budget jsonl line"))
			.collect();

		assert_eq!(Parsed.len(), Rows().len());

		for (Index, Row) in Rows().iter().enumerate() {
			assert_eq!(Parsed[Index]["kind"], "budget");

			assert_eq!(Parsed[Index]["id"], Row.ID);

			assert_eq!(Parsed[Index]["unit"], Row.Unit);

			assert_eq!(Parsed[Index]["baseline"], Rows_JSON[Index]["baseline"]);

			assert_eq!(Parsed[Index]["measured"], Rows_JSON[Index]["measured"]);

			assert_eq!(
				Parsed[Index]["evaluation"],
				Rows_JSON[Index]["evaluation"]
			);
		}

		assert!(
			Check(&Measured, &Baseline)
				.unwrap_err()
				.contains("selection.impact-producers")
		);
	}

	#[test]
	fn Evaluate_JSON_Trace_Only_Rows_Stay_Incomparable_And_Deterministic() {
		let Trace = Build(&Sample::default());

		let Json = Evaluate_JSON(&Trace, &Trace);

		assert_eq!(Json, Evaluate_JSON(&Trace, &Trace));

		let Rows_JSON = Json["rows"].as_array().expect("rows array");

		assert_eq!(Rows_JSON.len(), Rows().len());

		for Each in Rows_JSON {
			assert!(Each["baseline"].is_null());

			assert!(Each["measured"].is_null());

			assert!(Each["evaluation"].is_null());
		}

		assert_eq!(Json["summary"]["rows"], Rows().len() as u64);

		assert_eq!(Json["summary"]["evaluated"], 0);

		assert_eq!(Json["summary"]["comparable"], 0);

		assert_eq!(Json["summary"]["regressed"], 0);

		assert_eq!(Json["summary"]["incomparable"], Rows().len() as u64);

		let Lines = Evaluate_JSONL(&Trace, &Trace);

		assert_eq!(Lines, Evaluate_JSONL(&Trace, &Trace));

		let Parsed: Vec<serde_json::Value> = Lines
			.lines()
			.map(|Each| serde_json::from_str(Each).expect("budget jsonl line"))
			.collect();

		assert_eq!(Parsed.len(), Rows().len());

		assert!(Parsed.iter().all(|Each| {
			Each["kind"] == "budget" && Each["evaluation"].is_null()
		}));

		assert!(Check(&Trace, &Trace).is_ok());
	}
}

use bbtree::unsync::BBTreeMap;
