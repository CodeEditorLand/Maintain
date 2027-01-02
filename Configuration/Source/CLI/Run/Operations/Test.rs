//! # CLI::Run::Operations::Test: Run the crate's tests, scan telemetry, or run a scenario.
//!
//! ## Contract
//!
//! - `Fn(<Check>, <DryRun>, <Telemetry>, <Target>, <Scenario>,
//!   <Scenario_Schema>, <Output>, <Scenario_Argument>, <Changed>, <Affected>,
//!   <Owner>, <Generator>, <Shard>, <Full>, <Release>, <Plan>) -> Type<()>`:
//!   the `Test` verb: Run the crate's tests, scan built output for telemetry,
//!   run one declarative scenario (`Scenario::Command::Fn`), or emit the typed
//!   scenario JSON Schema (`--Scenario-Schema`).
//! - A `--Scenario` or `--Scenario-Schema` request takes precedence over
//!   `--Telemetry`; `--Telemetry` takes precedence over the test selection
//!   path; without any selection flag the existing `--Check`/`--DryRun` full
//!   `Test::Run::Fn` path is unchanged. A non-schema, non-dry scenario run
//!   persists process-local verification metrics through
//!   `Performance::Metrics::Emit::Verification::Fn` after
//!   `Scenario::Command::Fn` returns (pass or failure) with the full default
//!   Impact closure selection counts
//!   (`Performance::Metrics::Selection::Counts::Struct::Full_With_Impact`); a
//!   metrics write failure is printed and never changes the scenario verdict.
//! - `--Changed`, `--Affected`, `--Owner`, `--Generator`, `--Shard`, `--Full`,
//!   `--Release` or `--Plan` route through `Test::Impact::Build` and
//!   `Test::Shard::Run` (bounded parallel per-shard lanes over the selected
//!   suites; single-shard, unchanged and dry-run plans delegate to
//!   `Test::Impact::Run` unchanged): only affected Rust tests, vitest suites
//!   and TypeScript checks run, pass outcomes are reused from
//!   `Validate::Incremental` under stage `Maintain.Test`, `--Full`/`--Release`
//!   run the complete suite without caching, and `--Plan` prints the
//!   deterministic selection plan and runs nothing. After a non-dry run of a
//!   non-unchanged selection the test summary, shard lane bound and
//!   process-local verification outcomes are persisted into the single
//!   `Performance::Metrics` report through `Test::Impact::Emit_Metrics`
//!   (`Performance::Metrics::Emit::Verification::Fn`) with selection counts
//!   from `Performance::Metrics::Selection::Counts::Struct::For_Request`
//!   (Select counts plus Impact closure counts); a metrics write failure is
//!   printed and never fails the test verdict, and a failed suite run still
//!   persists its telemetry with a failed summary.
//! - `Scenario_Argument` entries are `Key=Value` context overrides; an entry
//!   without `=` is refused.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run the crate's tests, scan built output for telemetry, or run a scenario.
pub fn Fn(
	Check: bool,

	DryRun: bool,

	Telemetry: bool,

	Target: Vec<String>,

	Scenario: Option<String>,

	Scenario_Schema: bool,

	Output: Option<std::path::PathBuf>,

	Scenario_Argument: Vec<String>,

	Changed: bool,

	Affected: Vec<String>,

	Owner: Vec<String>,

	Generator: Vec<String>,

	Shard: Vec<String>,

	Full: bool,

	Release: bool,

	Plan: bool,
) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	if Scenario_Schema || Scenario.is_some() {
		let mut Overrides = BBTreeMap::new();

		for Entry in Scenario_Argument {
			let Some((Key, Value)) = Entry.split_once('=') else {
				return Err(RuntimeErrorEnum::Refused(format!(
					"--Scenario-Argument `{Entry}` must be Key=Value"
				)));
			};

			Overrides.insert(Key.to_string(), Value.to_string());
		}

		let Outcome = ::Scenario::Command::Fn(
			&LandRoot,
			Scenario.as_deref(),
			Scenario_Schema,
			Output.as_deref(),
			DryRun,
			&Overrides,
			Full || Release,
		);

		if !Scenario_Schema && !DryRun {
			if !Full && !Release {
				let Pruned = crate::Test::Cache::Prune(
					&LandRoot,
					"Maintain.Test",
					None,
					crate::Test::Cache::Maximum_Entries,
				);

				if Pruned.Pruned + Pruned.Corrupt + Pruned.Failed > 0 {
					println!("  {}", Pruned.Summary());
				}
			}

			let Selection =
				crate::Performance::Metrics::Selection::Counts::Struct::Full_With_Impact(
					&LandRoot,
				);

			if let Err(Why) =
				crate::Performance::Metrics::Emit::Verification::With_Bypass(
					&LandRoot,
					Selection,
					None,
					None,
					Full || Release,
				) {
				println!("  metrics\tunavailable\t{Why}");
			}
		}

		return Outcome;
	}

	if Telemetry {
		return crate::Test::Telemetry::Fn(&LandRoot, &Target, DryRun);
	}

	let Selection = Changed
		|| !Affected.is_empty()
		|| !Owner.is_empty()
		|| !Generator.is_empty()
		|| !Shard.is_empty()
		|| Full
		|| Release
		|| Plan;

	if !Selection {
		return crate::Test::Run::Fn(&LandRoot, Check, DryRun);
	}

	let Request = crate::Test::Impact::Request {
		Changed,

		Affected,

		Changed_Files: None,

		Owners: Owner,

		Generators: Generator,

		Shards: Shard,

		Full,

		Release,
	};

	let Selected = crate::Test::Impact::Build(&LandRoot, &Request)
		.map_err(RuntimeErrorEnum::Refused)?;

	if Plan {
		Selected.Print(false);

		return Ok(());
	}

	let Outcome = crate::Test::Shard::Run(&LandRoot, &Selected, Check, DryRun);

	if !DryRun && Selected.Mode != crate::Test::Impact::Mode::Unchanged {
		let Report_Summary = match &Outcome {
			Ok(Each) => *Each,

			Err(_) => {
				crate::Test::Impact::Summary {
					Selected: Selected.Suites.len(),

					Passed: 0,

					Cached: 0,

					Failed: 1,
				}
			},
		};

		let Select_Request = crate::Validate::Select::Request {
			Changed: Request.Changed && Request.Changed_Files.is_none(),

			Affected: Request.Affected.clone(),

			Owners: Request.Owners.clone(),

			Generators: Request.Generators.clone(),

			Shards: Request.Shards.clone(),
		};

		let Selection =
			crate::Performance::Metrics::Selection::Counts::Struct::For_Request(
				&LandRoot,
				&Select_Request,
			);

		if let Err(Why) = crate::Test::Impact::Emit_Metrics(
			&LandRoot,
			Selection,
			&Selected,
			&Report_Summary,
			Release,
			Some(crate::Test::Shard::Workers()),
		) {
			println!("  metrics\tunavailable\t{Why}");
		}
	}

	let Summary = Outcome.map_err(RuntimeErrorEnum::Refused)?;

	println!(
		"test-impact\tsuites={}\tpassed={}\tcached={}\tfailed={}",
		Summary.Selected, Summary.Passed, Summary.Cached, Summary.Failed
	);

	Ok(())
}

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Root;
