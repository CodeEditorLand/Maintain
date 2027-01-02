//! # Performance::Metrics::Budget::Rows: the one relative metrics budget table
//!
//! ## Contract
//!
//! - `Fn() -> &'static [Row::Struct]`: the one budget table covering cache
//!   effectiveness, why-rebuilt reasons, stage timings/failures, fact scan
//!   deltas, Gate/Validate selection savings and Impact closure counts, test
//!   suite cache misses/uncached runs/failed reruns/rebuild wall time/executed
//!   counts and shard-parallel failures, documentation/package/gate/validate
//!   reuse, package prune/invalidation snapshots, execution lane pressure,
//!   compaction decisions and build fan-out. A row whose telemetry is absent is
//!   `Incomparable`, never a regression.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

/// The one relative metrics budget table.
pub fn Fn() -> &'static [Row] {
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

use crate::Performance::Metrics::Budget::Row::Struct as Row;
