//! # Validate::Command: the `Maintain Validate` handler
//!
//! ## Contract
//!
//! - `Fn(Only, Strict, JSON, Quiet, Update_Baseline, Directory,
//!   Max_Total_Bytes, Max_File_Bytes, Require, Production, Changed, Affected,
//!   Owner, Generator, Plan) -> Type<()>`: resolves the Land root, maps the
//!   parsed clap fields into `Options::Struct`, runs `Validate::Run_Gated`,
//!   prints the aggregated report through `Report::Print`, and returns `Ok(())`
//!   only when the run passed.
//! - Change-impact selection: `--Changed`, `--Affected`, `--Owner` and
//!   `--Generator` build a deterministic `Validate::Select::Plan` over the
//!   existing `Registry` and `VerificationMatrix` metadata. The plan's
//!   validators become the effective `--Only` set (intersected with an explicit
//!   `--Only`; unknown `--Only` names stay in the set so `Validate::Run` still
//!   reports them). The plan is printed in text mode and added as the
//!   `selection` key of the JSON report. `--Plan` prints the plan only and runs
//!   no validator; `--Plan` without a selection filter prints the full matrix.
//! - Without any selection flag the handler is exactly the previous full
//!   `Maintain Validate` run; the default pipeline is untouched.
//! - With the opt-in `Reactor` Cargo feature and `LAND_REACTOR_VALIDATE`
//!   enabled, `Run_Gated` routes the run through `Validate::Proactor`
//!   (single-owner validation session); otherwise it is exactly
//!   `Validate::Run`.
//! - A failed run returns `Generator::Runtime::Error::Enum::Refused` with the error and
//!   warning counts; the shared `Hosted::CLI_Main!` entry point prints it and
//!   exits with status 1. Clap refuses an unknown flag with status 2 before
//!   this handler runs.
//! - `MUST NOT` parse flags or decide validator policy here (mechanism: every
//!   field is passed straight into `Options::Struct`; selection is delegated
//!   to `Validate::Select`).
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
/// (unknown owner/generator, failed changed-file discovery) or the root
/// resolution fails.
pub fn Fn(
	Only:Option<Vec<String>>,

	Strict:bool,

	JSON:bool,

	Quiet:bool,

	Update_Baseline:bool,

	Directory:Option<String>,

	Max_Total_Bytes:Option<String>,

	Max_File_Bytes:Option<String>,

	Require:bool,

	Production:bool,

	Changed:bool,

	Affected:Vec<String>,

	Owner:Vec<String>,

	Generator:Vec<String>,

	Plan:bool,
) -> Type<()> {
	let Land_Root = Root::Fn::Fn()?;

	let Selection_Requested = Changed
		|| !Affected.is_empty()
		|| !Owner.is_empty()
		|| !Generator.is_empty();

	let mut Selection:Option<Select::Plan> = None;

	let mut Effective_Only = Only.clone();

	if Selection_Requested || Plan {
		let Request = Select::Request {
			Changed,

			Affected,

			Owners:Owner,

			Generators:Generator,
		};

		let mut Selected =
			Select::Build(&Land_Root, &Request).map_err(Enum::Refused)?;

		if Plan {
			if let Some(Names) = Only.as_ref() {
				let Known = crate::Validate::Known_Names();

				let Names:Vec<String> = Names
					.iter()
					.map(|Name| Name.trim().to_string())
					.filter(|Name| !Name.is_empty())
					.collect();

				for Name in &Names {
					if !Known.iter().any(|Each| *Each == Name.as_str()) {
						return Err(Enum::Refused(format!(
							"unknown validator '{Name}'"
						)));
					}
				}

				Selected.Restrict_Validators(&Names);
			}

			if JSON {
				let Text = serde_json::to_string_pretty(&Selected.To_JSON())
					.unwrap_or_else(|_| String::from("{}"));

				println!("{Text}");
			} else {
				Selected.Print(Quiet);
			}

			return Ok(());
		}

		if Selection_Requested {
			let Selected_Names = Selected.Validator_Names();

			Effective_Only = match Only {
				Some(Names) => {
					let Known = crate::Validate::Known_Names();

					let mut Out:Vec<String> = Vec::new();

					for Name in Names {
						let Trimmed = Name.trim().to_string();

						if Trimmed.is_empty() {
							continue;
						}

						let Impacted = Selected_Names
							.iter()
							.any(|Each| Each == &Trimmed);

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

	let Options = crate::Validate::Options::Struct {
		Root:Some(Land_Root),

		Strict,

		JSON,

		Quiet,

		Update_Baseline,

		Only:Effective_Only,

		Directory,

		Max_Total_Bytes,

		Max_File_Bytes,

		Require,

		Production,
	};

	let Report = crate::Validate::Run_Gated(&Options);

	let Passed = match JSON {
		true => {
			let Extra = Selection
				.as_ref()
				.map(|Each| ("selection", Each.To_JSON()));

			Report.Print_With(true, Quiet, Strict, Extra)
		},

		false => {
			if let Some(Selected) = &Selection {
				Selected.Print(Quiet);
			}

			Report.Print(false, Quiet, Strict)
		},
	};

	match Passed {
		true => Ok(()),

		false => {
			let Counts = Report.Counts();

			Err(Enum::Refused(format!(
				"validation failed: {} error(s), {} warning(s)",
				Counts.Error, Counts.Warning
			)))
		},
	}
}

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Validate::Select,
};
use ::Runtime::Root;
