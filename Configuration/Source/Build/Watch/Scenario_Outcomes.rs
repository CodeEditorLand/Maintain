//! # Build::Watch::Scenario_Outcomes: one public watch-loop leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Watch::Scenario_Outcomes` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Watch` router; behavior is unchanged.

/// Run selected declarative scenarios through the cached scenario runner and
/// fold each verdict into one `Scenario:<ID>` gate outcome. Full/fallback plans
/// bypass the scenario cache so Release/Full semantics stay uncached.
pub fn Fn(
	Root: &Path,

	Scenarios: &[String],

	Bypass_Cache: bool,
) -> Vec<crate::Gate::Outcome::GateOutcomeRow> {
	let Overrides = bbtree::unsync::BBTreeMap::new();

	Scenarios
		.iter()
		.map(|ID| {
			let Outcome = ::Scenario::Runner::Entry::Run_With_Mode::Fn(
				Root,
				ID,
				false,
				&Overrides,
				Bypass_Cache,
			);

			let Result = match Outcome {
				Ok(Each) => {
					match Each.Report.Verdict {
						::Scenario::Report::Verdict::Pass => Ok(()),

						::Scenario::Report::Verdict::Fail => {
							Err(format!(
								"scenario {ID} failed: {} failed, {} errored of {} steps",
								Each.Report.Summary.Failed,
								Each.Report.Summary.Errored,
								Each.Report.Summary.Total,
							))
						},
					}
				},

				Err(Why) => Err(Why),
			};

			crate::Gate::Outcome::GateOutcomeRow::New(
				&format!("Scenario:{ID}"),
				Result,
			)
		})
		.collect()
}


use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
