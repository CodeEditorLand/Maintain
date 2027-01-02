//! # Build::Watch::Run: one public watch-loop leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Watch::Run` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Watch` router; behavior is unchanged.

/// Execute one change-driven plan with the real owners.
///
/// # Errors
///
/// Returns an error when the single-builder lock is held by another live
/// build, when an affected stage fails, or when a selected test suite fails.
pub fn Fn(Root: &Path, Plan: &Plan, DryRun: bool) -> Result<Report, String> {
	let Bypass = Plan.Bypasses_Cache();

	// Each changed non-dry cycle owns its prune snapshots: clear the previous
	// cycle's process-local snapshots so a failed cycle that skips maintenance
	// (or a bypass cycle) reports no stale prune, while a successful cached
	// cycle repopulates them through `Prune_Plan`. Pending invalidation counts
	// stay intact.
	if !DryRun && !Plan.Is_Unchanged() {
		crate::Validate::Incremental::Clear_Last_Prune();

		crate::Build::Package::Cache::Clear_Last_Prune();
	}

	let _ = Invalidate_Plan(Root, Plan, DryRun);

	let Outcome = Run_With(
		Root,
		Plan,
		DryRun,
		|Stages| {
			match Bypass {
				true => {
					crate::Build::Pipeline::Execution::Run_Stages_Full_Deferred::Fn(
						Root, Stages,
					)
					.map(Some)
				},

				false => {
					crate::Build::Pipeline::Execution::Run_Stages_Deferred::Fn(Root, Stages)
						.map(Some)
				},
			}
		},
		|Selection| {
			let mut Outcomes =
				crate::Gate::Incremental::Run_With_Plan(Root, Selection, true);

			let Scenario_IDs: Vec<String> = Selection
				.Scenarios
				.iter()
				.map(|Each| Each.Name.clone())
				.collect();

			Outcomes.extend(Scenario_Outcomes(Root, &Scenario_IDs, Bypass));

			Outcomes
		},
		|Tests| {
			let _Deferred =
				crate::Test::Cache::Defer_Maintenance_Scope::Enter();

			crate::Test::Shard::Run(Root, Tests, false, DryRun)
		},
	);

	let mut Outcome = Outcome;

	if !DryRun && !Plan.Is_Unchanged() {
		// Post-cycle maintenance and Pipeline context attachment run before the
		// metrics emit so the stored Pipeline_Row and top-level
		// Verification_Prune describe this cycle instead of the deferred stage
		// runner's empty context. Persist/prune still run only on a successful
		// cycle (matching the previous error path, which emits failed metrics
		// and then returns the error).
		if let Ok(Each) = &mut Outcome {
			let _ = crate::Validate::Impact::Persist(Root);

			Each.Verification_Prune = Prune_Plan(Root, Plan, DryRun);

			let Impact = Plan.Impact_Closure();

			Each.Impact = Some(Impact.clone());

			if let Some(Pipeline) = Each.Pipeline.take() {
				let mut Pipeline = Pipeline.With_Impact(Impact);

				if let Some(Prune) = &Each.Verification_Prune {
					Pipeline = Pipeline.With_Verification_Prune(Prune.clone());
				}

				Each.Pipeline = Some(Pipeline);
			}
		}

		let Report_Summary = match &Outcome {
			Ok(Each) => Each.Tests,

			Err(_) => {
				crate::Test::Impact::Summary {
					Selected: Plan.Tests.Suites.len(),

					Passed: 0,

					Cached: 0,

					Failed: 1,
				}
			},
		};

		// The deferred stage runner emitted a Pipeline row with no Impact/prune
		// context; re-emit the attached row before the test/verification
		// metrics so Emit::Support::Preserve_Pipeline carries it into the final
		// metrics report.
		if let Ok(Each) = &Outcome {
			if let Some(Pipeline) = &Each.Pipeline {
				let _ = crate::Performance::Metrics::Emit::Pipeline::Fn(
					Root, Pipeline,
				);
			}
		}

		let Selection =
			crate::Performance::Metrics::Selection::Counts::Struct::From_Plan(
				&Plan.Verification,
			)
			.With_Closure(&Plan.Impact_Closure());

		if let Err(Why) = crate::Test::Impact::Emit_Metrics(
			Root,
			Some(Selection),
			&Plan.Tests,
			&Report_Summary,
			Bypass,
			Some(crate::Test::Shard::Workers()),
		) {
			println!("  metrics\tunavailable\t{Why}");
		}
	}

	let Outcome = Outcome?;

	Ok(Outcome)
}


use super::Scenario_Outcomes::Fn as Scenario_Outcomes;
use super::Invalidate_Plan::Fn as Invalidate_Plan;
use super::Prune_Plan::Fn as Prune_Plan;
use super::Run_With::Fn as Run_With;
use super::Plan::Struct as Plan;
use super::Report::Struct as Report;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
