//! # CLI::Run::Inspect::Report::Gate: Run the shared-model validation gates.
//!
//! ## Contract
//!
//! - `Fn(Out, Changed, Affected, Owner, Generator, Shard, Plan, Full, Release,
//!   Outcomes, JSON, JSONL) -> Type<()>`: the `Gate` verb.
//!   - Without a selection flag: run the full release gate `Gate::Fn()` (all
//!     `Gate::Checks` rows and all derivation gates, through the shared stage
//!     cache), then the shell and boundary checks.
//!   - With `--Changed`, `--Affected`, `--Owner`, `--Generator` or `--Shard`:
//!     build the deterministic `Validate::Select::Plan`, print it, and run only
//!     the impacted checks through `Gate::Incremental::Run_Request`; selected
//!     validators collapse into `ValidationHarnessCheck`. Unmapped changed
//!     files fall back to the full uncached gate.
//!   - `--Full` / `--Release`: bypass every gate cache (whole-harness and
//!     per-check) and ignore every selection flag; run
//!     `Gate::Incremental::Run_Full_Uncached` so every check runs fresh and the
//!     run never narrows.
//!   - `--Plan`: print the Select plan plus its Impact closure in text mode, or
//!     the plan JSON with the `impact` closure key under `--JSON`, and run no
//!     gate; an unknown owner or generator, a git failure or a plan build
//!     failure is refused.
//!   - `--JSON`: print the gate report through the shared
//!     `ValidateModel::Report::Print_With_Extras` owner with `selection`,
//!     `impact`, `outcomes`, `shard_provenance`, `certificate_outcomes`,
//!     `savings`, `verification_prune` and `full` keys; `shard_provenance` is
//!     `Provenance::Shard::Report_JSON` (per-shard Merkle roots, shard
//!     outcomes, certificate outcomes and certificate collector) and
//!     `certificate_outcomes` is `Validate::Certificate::Outcomes_JSON`;
//!     `--JSONL` prints the report JSONL, the shared outcomes JSONL, one
//!     `shard-provenance` line, one `certificate-outcomes` line, one `impact`
//!     line, one savings line and one `verification-prune` line; `--Outcomes`
//!     prints the shared verification outcomes, a selection/cache savings
//!     summary and the verification-prune summary in text.
//!   - Non-`--Full`/`--Release` runs call the shared
//!     `Validate::Incremental::Prune_Except` once after the gate outcomes,
//!     excluding `Generic_Prune_Excluded_Namespaces`: Gate-owned namespaces are
//!     pruned once by `Gate::Incremental::Prune_Owned` and Validate-owned
//!     namespaces once by `Validate::Prune_Ledger` when the validation harness
//!     runs, so the report carries fresh prune/invalidation counts without a
//!     duplicate Gate or Validate pass. Full/release runs skip maintenance to
//!     preserve uncached semantics.
//!   - Shell and boundary checks always run after gate outcomes; every outcome
//!     is written to `--Out` when present; any failed outcome is refused with
//!     the failed names.
//! - `MUST NOT` parse flags or decide selection policy here (mechanism: clap
//!   owns flag spelling and `Validate::Select`/`Gate::Incremental` own
//!   selection).
//!
//! ## Limits
//!
//! - `--Plan` is informational and returns `Ok(())`; it runs no gate and no
//!   boundary check.
//! - Full Gate remains available for release/final verification by omitting
//!   every selection flag; `--Full` / `--Release` force the uncached complete
//!   matrix, and `LAND_REACTOR_BUILD=0` disables every stage cache globally.

/// Run the shared-model validation gates.
pub fn Fn(
	Out: Option<std::path::PathBuf>,

	Changed: bool,

	Affected: Vec<String>,

	Owner: Vec<String>,

	Generator: Vec<String>,

	Shard: Vec<String>,

	Plan: bool,

	Full: bool,

	Release: bool,

	Show_Outcomes: bool,

	JSON: bool,

	JSONL: bool,
) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Force_Full = Full || Release;

	let Selection_Requested = !Force_Full
		&& (Changed
			|| !Affected.is_empty()
			|| !Owner.is_empty()
			|| !Generator.is_empty()
			|| !Shard.is_empty());

	let mut Outcomes: Vec<crate::Gate::Outcome::GateOutcomeRow> = Vec::new();

	let mut Selection: Option<crate::Validate::Select::Plan> = None;

	if Selection_Requested || Plan {
		let Request = match Force_Full {
			true => crate::Validate::Select::Request::default(),

			false => {
				crate::Validate::Select::Request {
					Changed,

					Affected,

					Owners: Owner,

					Generators: Generator,

					Shards: Shard,
				}
			},
		};

		if Plan {
			let Selected = crate::Validate::Select::Build(&LandRoot, &Request)
				.map_err(RuntimeErrorEnum::Refused)?;

			if JSON {
				let Value =
					crate::Validate::Impact::Plan_JSON(&LandRoot, &Selected)
						.unwrap_or_else(
							|Why| serde_json::json!({ "error": Why }),
						);

				println!(
					"{}",
					serde_json::to_string_pretty(&Value)
						.unwrap_or_else(|_| String::from("{}"))
				);
			} else {
				Selected.Print(false);

				crate::Validate::Impact::Print_Plan_Closure(
					&LandRoot, &Selected, false,
				);
			}

			return Ok(());
		}

		let Result = crate::Gate::Incremental::Run_Request(&LandRoot, &Request)
			.map_err(RuntimeErrorEnum::Refused)?;

		Result.Plan.Print(false);

		crate::Validate::Impact::Print_Plan_Closure(
			&LandRoot,
			&Result.Plan,
			false,
		);

		Outcomes = Result.Outcomes;

		Selection = Some(Result.Plan);
	} else if Force_Full {
		Outcomes = crate::Gate::Incremental::Run_Full_Uncached(&LandRoot);
	} else {
		Outcomes = crate::Gate::Fn();
	}

	Outcomes.extend(crate::Gate::Shell::Fn(&LandRoot));

	match ::Boundary::Check::Fn(&LandRoot) {
		Ok(Detail) => {
			Outcomes.push(crate::Gate::Outcome::GateOutcomeRow {
				Detail,
				Name: "MaintainBoundary".to_string(),
				Passed: true,
			});
		},

		Err(Detail) => {
			Outcomes.push(crate::Gate::Outcome::GateOutcomeRow {
				Detail,
				Name: "MaintainBoundary".to_string(),
				Passed: false,
			});
		},
	}

	match ::Boundary::Check::Check_Elements::Fn(&LandRoot) {
		Ok(Detail) => {
			Outcomes.push(crate::Gate::Outcome::GateOutcomeRow {
				Detail,
				Name: "ElementBoundary".to_string(),
				Passed: true,
			});
		},

		Err(Detail) => {
			Outcomes.push(crate::Gate::Outcome::GateOutcomeRow {
				Detail,
				Name: "ElementBoundary".to_string(),
				Passed: false,
			});
		},
	}

	if !Force_Full {
		let _ = crate::Validate::Incremental::Prune_Except(
			&LandRoot,
			crate::Validate::Incremental::Generic_Prune_Excluded_Namespaces,
			None,
			crate::Validate::Incremental::Maximum_Entries,
		);
	}

	let mut Failed: Vec<String> = Vec::new();

	let mut Lines = String::new();

	for Each in &Outcomes {
		let Word = match Each.Passed {
			true => Evidential::Record::Word::Enum::RecordWord::Pass,

			false => Evidential::Record::Word::Enum::RecordWord::Fail,
		};

		Lines.push_str(&Evidential::Record::Text::Fn(
			Word,
			&[&Each.Name, &Each.Detail],
		));

		Lines.push('\n');

		if !Each.Passed {
			Failed.push(Each.Name.clone());
		}
	}

	let Report = ::ValidateModel::Report::Report {
		Name: String::from("gate"),

		Results: Outcomes
			.iter()
			.map(|Each| {
				::ValidateModel::Report::Result {
					Check: Each.Name.clone(),

					Detail: Each.Detail.clone(),

					Level: match Each.Passed {
						true => ::ValidateModel::Report::Level::Pass,

						false => ::ValidateModel::Report::Level::Error,
					},
				}
			})
			.collect(),
	};

	let Impact = match &Selection {
		Some(Plan) => {
			crate::Validate::Impact::Closure_From_Plan(&LandRoot, Plan)
		},

		None => {
			crate::Validate::Impact::Closure_JSON(
				&LandRoot,
				&crate::Validate::Select::Request::default(),
			)
		},
	}
	.unwrap_or_else(|Why| serde_json::json!({ "error": Why }));

	let Extras: Vec<(&str, serde_json::Value)> = vec![
		("full", serde_json::json!(Force_Full)),
		("impact", Impact),
		("outcomes", crate::Validate::Incremental::Outcomes_JSON(&LandRoot)),
		("shard_provenance", crate::Provenance::Shard::Report_JSON(&LandRoot)),
		(
			"certificate_outcomes",
			crate::Validate::Certificate::Outcomes_JSON(&LandRoot),
		),
		(
			"savings",
			crate::Validate::Incremental::Savings_JSON(
				&LandRoot,
				Selection.as_ref(),
				&Hosted::Stage::Read(),
				"Maintain.Gate",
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

	if JSON {
		Report.Print_With_Extras(true, false, false, &Extras);
	} else if JSONL {
		print!("{}", Report.To_JSONL(false));

		print!("{}", crate::Validate::Incremental::Outcomes_JSONL(&LandRoot));

		println!(
			"{}",
			serde_json::json!({"kind":"shard-provenance","shard_provenance":crate::Provenance::Shard::Report_JSON(&LandRoot)})
		);

		println!(
			"{}",
			serde_json::json!({"kind":"certificate-outcomes","certificate_outcomes":crate::Validate::Certificate::Outcomes_JSON(&LandRoot)})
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
			&LandRoot,
			Selection.as_ref(),
			&Hosted::Stage::Read(),
			"Maintain.Gate",
		);

		println!("{}", serde_json::json!({"kind":"savings","savings":Savings}));

		if let Some(Prune) = crate::Validate::Incremental::Last_Prune() {
			println!(
				"{}",
				serde_json::json!({"kind":"verification-prune","verification_prune":Prune.To_JSON()})
			);
		}
	} else {
		for Each in &Outcomes {
			let Word = match Each.Passed {
				true => Evidential::Record::Word::Enum::RecordWord::Pass,

				false => Evidential::Record::Word::Enum::RecordWord::Fail,
			};

			::Runtime::Report::Line::Fn(Word, &[&Each.Name, &Each.Detail]);
		}

		if Show_Outcomes {
			crate::Validate::Incremental::Print_Outcomes(
				&LandRoot, false, false, false,
			);

			println!(
				"SAVINGS {}",
				crate::Validate::Incremental::Savings_Summary(
					&LandRoot,
					Selection.as_ref(),
					&Hosted::Stage::Read(),
					"Maintain.Gate",
				)
			);

			if let Some(Prune) = crate::Validate::Incremental::Last_Prune() {
				println!("VERIFICATION-PRUNE {}", Prune.Summary());
			}
		}
	}

	match Out {
		Some(Out) => {
			Hosted::File::Writes::WriteChanged::Fn(&Out, &Lines).map_err(|Cause| {
				::Generator::Runtime::Error::RuntimeErrorEnum::IO(
					std::io::Error::other(Cause),
				)
			})?;

			let _ = Hosted::Scan::Cache::Invalidate_Any(&Out);
		},

		None => {},
	}

	match Failed.is_empty() {
		true => Ok(()),

		false => {
			Err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
				format!("gates failed: {}", Failed.join(", ")),
			))
		},
	}
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Root;
