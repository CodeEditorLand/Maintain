//! # Validate::Command: the `Maintain Validate` handler
//!
//! ## Contract
//!
//! - `Fn(Only, Strict, JSON, Quiet, Update_Baseline, Directory,
//!   Max_Total_Bytes, Max_File_Bytes, Require, Production, Changed, Affected,
//!   Owner, Generator, Shard, Plan, Full, Release, Outcomes, JSONL) ->
//!   Type<()>`: resolves the Land root, maps the parsed clap fields into
//!   `Options::Struct`, runs `Validate::Run_Gated`, prints the aggregated
//!   report through `Report::Print*`, and returns `Ok(())` only when the run
//!   passed.
//! - Change-impact selection: `--Changed`, `--Affected`, `--Owner`,
//!   `--Generator` and `--Shard` build a deterministic `Validate::Select::Plan`
//!   over the existing `Registry` and `VerificationMatrix` metadata. The plan's
//!   validators become the effective `--Only` set (intersected with an explicit
//!   `--Only`; unknown `--Only` names stay in the set so `Validate::Run` still
//!   reports them). The plan is printed in text mode and added as the
//!   `selection` key of the JSON report. `--Plan` prints the plan only and runs
//!   no validator; it also prints the Impact closure (`Validate::Impact`: fact
//!   families/producers/artifacts/stages/shards/cross-owner/cross-shard/
//!   reasons) in text mode and adds the `impact` key to the `--Plan --JSON`
//!   plan object. `--Plan` without a selection filter prints the full matrix.
//! - `--Full` / `--Release`: bypass the shared verification pass-outcome cache
//!   (`Options.No_Cache`) and ignore every impact-selection flag so the run
//!   never narrows; an explicit `--Only` still selects names. `--Release` also
//!   runs the uncached `Documentation::Run::Verify` after the validators pass.
//! - Reports: `--JSON` adds the `selection`, `impact`, `outcomes`,
//!   `shard_provenance`, `certificate_outcomes`, `savings`,
//!   `verification_prune` and `full` keys through
//!   `ValidateModel::Report::Print_With_Extras`; `shard_provenance` is
//!   `Provenance::Shard::Report_JSON` (per-shard Merkle roots, shard outcomes,
//!   certificate outcomes and certificate collector) and `certificate_outcomes`
//!   is `Validate::Certificate::Outcomes_JSON`; `--JSONL` prints the report's
//!   canonical JSON lines plus the shared outcomes JSONL, one
//!   `shard-provenance` line, one `certificate-outcomes` line, one `impact`
//!   line, one savings line and one verification-prune line; `--Outcomes`
//!   prints the shared verification outcomes and a selection/cache savings
//!   summary in text mode. Plain text output is unchanged when the new flags
//!   are omitted.
//! - Prune snapshot: the handler clears only the process-local last-prune
//!   snapshot (`Validate::Incremental::Clear_Last_Prune`, pending invalidation
//!   counts preserved) before running. `Validate::Run`/`Prune_Ledger` prunes
//!   the Validate and certificate namespaces once on a passing cached run; only
//!   a passing non-Full/Release run that did not already prune falls back to
//!   one shared `Prune_Except(Gate_Owned_Namespaces)` pass (skipped inside a
//!   `Bypass_Scope`). Failed, Full/Release and bypass runs never prune and
//!   report no `verification_prune` snapshot, so a prior same-process prune can
//!   never leak into this invocation's report.
//! - Without any selection flag the handler is exactly the previous full
//!   `Maintain Validate` run; the default pipeline is untouched.
//! - With the opt-in `Reactor` Cargo feature and `LAND_REACTOR_VALIDATE`
//!   enabled, `Run_Gated` routes the run through `Validate::Proactor`
//!   (single-owner validation session); otherwise it is exactly
//!   `Validate::Run`.
//! - A failed run returns `Generator::Runtime::Error::Enum::Refused` with the
//!   error and warning counts; the shared `Hosted::CLI_Main!` entry point
//!   prints it and exits with status 1. Clap refuses an unknown flag with
//!   status 2 before this handler runs.
//! - `MUST NOT` parse flags or decide validator policy here (mechanism: every
//!   field is passed straight into `Options::Struct`; selection is delegated to
//!   `Validate::Select`).
//!
//! ## Limits
//!
//! - `--Help` is owned by clap on the verb variant, not by this handler.
//! - JSON output goes to stdout; a refused run still prints the JSON report
//!   before the error line goes to stderr.
//! - `--Plan` is informational and returns `Ok(())`; only an unknown owner or
//!   generator, a git failure or an unknown `--Only` name under `--Plan` is
//!   refused.

/// Run the static validation suite over the tree.
///
/// # Errors
///
/// Returns `Enum::Refused` when any selected validator has an error (or a
/// warning under `--Strict`), when the impact selection cannot be built
/// (unknown owner/generator, failed changed-file discovery), when release
/// documentation verification fails or the root resolution fails.
pub fn Fn(
	Only: Option<Vec<String>>,

	Strict: bool,

	JSON: bool,

	Quiet: bool,

	Update_Baseline: bool,

	Directory: Option<String>,

	Max_Total_Bytes: Option<String>,

	Max_File_Bytes: Option<String>,

	Require: bool,

	Production: bool,

	Changed: bool,

	Affected: Vec<String>,

	Owner: Vec<String>,

	Generator: Vec<String>,

	Shard: Vec<String>,

	Plan: bool,

	Full: bool,

	Release: bool,

	Outcomes: bool,

	JSONL: bool,
) -> ErrorResultType<()> {
	let Land_Root = Root::Fn::Fn()?;

	let Force_Full = Full || Release;

	let Selection_Requested = !Force_Full
		&& (Changed
			|| !Affected.is_empty()
			|| !Owner.is_empty()
			|| !Generator.is_empty()
			|| !Shard.is_empty());

	let mut Selection: Option<Select::Plan> = None;

	let mut Effective_Only = Only.clone();

	if Selection_Requested || Plan {
		let Request = match Force_Full {
			true => Select::Request::default(),

			false => {
				Select::Request {
					Changed,

					Affected,

					Owners: Owner,

					Generators: Generator,

					Shards: Shard,
				}
			},
		};

		let mut Selected = Select::Build(&Land_Root, &Request)
			.map_err(RuntimeErrorEnum::Refused)?;

		if Plan {
			if let Some(Names) = Only.as_ref() {
				let Known = crate::Validate::Known_Names();

				let Names: Vec<String> = Names
					.iter()
					.map(|Name| Name.trim().to_string())
					.filter(|Name| !Name.is_empty())
					.collect();

				for Name in &Names {
					if !Known.iter().any(|Each| *Each == Name.as_str()) {
						return Err(RuntimeErrorEnum::Refused(format!(
							"unknown validator '{Name}'"
						)));
					}
				}

				Selected.Restrict_Validators(&Names);
			}

			if JSON {
				let Value =
					crate::Validate::Impact::Plan_JSON(&Land_Root, &Selected)
						.unwrap_or_else(
							|Why| serde_json::json!({ "error": Why }),
						);

				let Text = serde_json::to_string_pretty(&Value)
					.unwrap_or_else(|_| String::from("{}"));

				println!("{Text}");
			} else {
				Selected.Print(Quiet);

				crate::Validate::Impact::Print_Plan_Closure(
					&Land_Root, &Selected, Quiet,
				);
			}

			return Ok(());
		}

		if Selection_Requested {
			let Selected_Names = Selected.Validator_Names();

			Effective_Only = match Only {
				Some(Names) => {
					let Known = crate::Validate::Known_Names();

					let mut Out: Vec<String> = Vec::new();

					for Name in Names {
						let Trimmed = Name.trim().to_string();

						if Trimmed.is_empty() {
							continue;
						}

						let Impacted =
							Selected_Names.iter().any(|Each| Each == &Trimmed);

						let Unknown =
							!Known.iter().any(|Each| *Each == Trimmed.as_str());

						if (Impacted || Unknown) && !Out.contains(&Trimmed) {
							Out.push(Trimmed);
						}
					}

					Some(Out)
				},

				None => Some(Selected_Names),
			};

			Selection = Some(Selected);
		}
	}

	let Options = ::ValidateModel::Options::ValidateModelOptionsRow {
		Root: Some(Land_Root.clone()),

		Strict,

		JSON,

		Quiet,

		Update_Baseline,

		Only: Effective_Only,

		Directory,

		Max_Total_Bytes,

		Max_File_Bytes,

		Require,

		Production,

		No_Cache: Force_Full,
	};

	crate::Validate::Incremental::Clear_Last_Prune();

	let Report = crate::Validate::Run_Gated(&Options);

	let Passed = !Report
		.Results
		.iter()
		.any(|Each| Each.Level == ::ValidateModel::Report::Level::Error);

	if !Force_Full
		&& !crate::Validate::Incremental::Bypass_Active()
		&& Passed
		&& crate::Validate::Incremental::Last_Prune().is_none()
	{
		let _ = crate::Validate::Incremental::Prune_Except(
			&Land_Root,
			crate::Validate::Incremental::Gate_Owned_Namespaces,
			None,
			crate::Validate::Incremental::Maximum_Entries,
		);
	}

	let Impact = match &Selection {
		Some(Plan) => {
			crate::Validate::Impact::Closure_From_Plan(&Land_Root, Plan)
		},

		None => {
			crate::Validate::Impact::Closure_JSON(
				&Land_Root,
				&Select::Request::default(),
			)
		},
	}
	.unwrap_or_else(|Why| serde_json::json!({ "error": Why }));

	let Extras: Vec<(&str, serde_json::Value)> = vec![
		("full", serde_json::json!(Force_Full)),
		("impact", Impact),
		("outcomes", crate::Validate::Incremental::Outcomes_JSON(&Land_Root)),
		("shard_provenance", crate::Provenance::Shard::Report_JSON(&Land_Root)),
		(
			"certificate_outcomes",
			crate::Validate::Certificate::Outcomes_JSON(&Land_Root),
		),
		(
			"savings",
			crate::Validate::Incremental::Savings_JSON(
				&Land_Root,
				Selection.as_ref(),
				&Hosted::Stage::Read(),
				"Maintain.Validate",
			),
		),
		(
			"selection",
			Selection
				.as_ref()
				.map(|Each| Each.To_JSON())
				.unwrap_or(serde_json::Value::Null),
		),
		(
			"verification_prune",
			crate::Validate::Incremental::Last_Prune()
				.map(|Each| Each.To_JSON())
				.unwrap_or(serde_json::Value::Null),
		),
	];

	let Passed = if JSON {
		Report.Print_With_Extras(true, Quiet, Strict, &Extras)
	} else if JSONL {
		print!("{}", Report.To_JSONL(Strict));

		print!("{}", crate::Validate::Incremental::Outcomes_JSONL(&Land_Root));

		println!(
			"{}",
			serde_json::json!({"kind":"shard-provenance","shard_provenance":crate::Provenance::Shard::Report_JSON(&Land_Root)})
		);

		println!(
			"{}",
			serde_json::json!({"kind":"certificate-outcomes","certificate_outcomes":crate::Validate::Certificate::Outcomes_JSON(&Land_Root)})
		);

		if let Some(Impact) =
			Extras.iter().find(|Each| Each.0 == "impact").map(|Each| &Each.1)
		{
			println!(
				"{}",
				serde_json::json!({"kind":"impact","impact":Impact})
			);
		}

		let Savings = crate::Validate::Incremental::Savings_JSON(
			&Land_Root,
			Selection.as_ref(),
			&Hosted::Stage::Read(),
			"Maintain.Validate",
		);

		println!("{}", serde_json::json!({"kind":"savings","savings":Savings}));

		if let Some(Prune) = crate::Validate::Incremental::Last_Prune() {
			println!(
				"{}",
				serde_json::json!({"kind":"verification-prune","verification_prune":Prune.To_JSON()})
			);
		}

		Report.Ok(Strict)
	} else {
		if let Some(Selected) = &Selection {
			Selected.Print(Quiet);

			crate::Validate::Impact::Print_Plan_Closure(
				&Land_Root, Selected, Quiet,
			);
		}

		if Outcomes {
			crate::Validate::Incremental::Print_Outcomes(
				&Land_Root, false, false, Quiet,
			);

			if !Quiet {
				println!(
					"SAVINGS {}",
					crate::Validate::Incremental::Savings_Summary(
						&Land_Root,
						Selection.as_ref(),
						&Hosted::Stage::Read(),
						"Maintain.Validate",
					)
				);

				if let Some(Prune) = crate::Validate::Incremental::Last_Prune()
				{
					println!("VERIFICATION-PRUNE {}", Prune.Summary());
				}
			}
		}

		Report.Print(false, Quiet, Strict)
	};

	let Metrics_Selection = match &Selection {
		Some(Plan) => {
			Some(crate::Performance::Metrics::Selection::Counts::Struct::For_Plan(
				&Land_Root, Plan,
			))
		},

		None => {
			crate::Performance::Metrics::Selection::Counts::Struct::Full_With_Impact(&Land_Root)
		},
	};

	let _ = crate::Performance::Metrics::Emit::Process::With_Bypass(
		&Land_Root,
		Metrics_Selection,
		None,
		Force_Full,
	);

	if Passed && Release {
		crate::Documentation::Run::Verify(&Land_Root, &[], true)?;
	}

	match Passed {
		true => Ok(()),

		false => {
			let Counts = Report.Counts();

			Err(RuntimeErrorEnum::Refused(format!(
				"validation failed: {} error(s), {} warning(s)",
				Counts.Error, Counts.Warning
			)))
		},
	}
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Root;

use crate::Validate::Select;
