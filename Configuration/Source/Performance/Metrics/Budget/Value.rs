//! # Performance::Metrics::Budget::Value: the measured value of one budget ID
//!
//! ## Contract
//!
//! - `Fn(&Report, ID) -> Option<u64>`: extracts one metric when its source
//!   telemetry is present in the report; a missing optional owner
//!   (cache/fact scan/selection/execution) or an empty stage trace contributes
//!   no value and stays `Incomparable`, never a regression.
//! - `Stage_Sum`, `Stage_Prefix_Misses`, `Why_Count` and `Layout_Sum`: private
//!   child leaves projecting one stage field, prefix misses, why-rebuilt counts
//!   and shared cache layout field for `Fn`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

pub(super) mod Layout_Sum;

pub(super) mod Stage_Prefix_Misses;

pub(super) mod Stage_Sum;

pub(super) mod Why_Count;

/// The measured value of one budget ID, when its source telemetry is present.
pub fn Fn(Report: &crate::Performance::Metrics::Report::Row::Struct, ID: &str) -> Option<u64> {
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

use self::Layout_Sum::Fn as Layout_Sum;
use self::Stage_Prefix_Misses::Fn as Stage_Prefix_Misses;
use self::Stage_Sum::Fn as Stage_Sum;
use self::Why_Count::Fn as Why_Count;
