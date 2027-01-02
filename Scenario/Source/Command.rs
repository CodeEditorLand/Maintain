//! # Scenario::Command: the `Maintain Test --Scenario` entry point
//!
//! ## Contract
//!
//! - `Fn(Land_Root, Scenario, Scenario_Schema, Output, DryRun, Arguments,
//!   Bypass_Cache) -> Type<()>`:
//!   - `Scenario_Schema = true`: prints the typed scenario JSON Schema artifact
//!     (`land.scenario-runner.schema/1`) to stdout and, when `Output` is given,
//!     writes it there too.
//!   - `Scenario = Some(<built-in id | TOML path>)`: runs the scenario through
//!     `Runner::Entry::Run::Fn`, prints the Markdown report and, when `Output`
//!     is given, writes the `land.scenario-runner.report/1` JSON report there.
//!     A scenario that produced a `parity_report` artifact also writes that
//!     artifact to the sibling `<Output stem>.parity.json` unless
//!     `parity_output` already named its destination.
//!   - A scenario that evaluated typed assertions also writes the collected
//!     `land.verification.outcome/1` documents to the sibling `<Output
//!     stem>.outcomes.json`.
//!   - A non-`PASS` verdict is refused with the failed and errored counts.
//!   - `Bypass_Cache` (Full/Release runs) executes the scenario uncached
//!     through `Runner::Entry::Run_With_Mode::Fn`; the cached report/artifacts
//!     replay and output writing are otherwise unchanged.
//! - `MUST` return `Generator::Runtime::Error::Enum::Refused` for every
//!   failure; the CLI already prints it and exits non-zero.
//!
//! ## Limits
//!
//! - One scenario per invocation; the CLI is the loop for several scenarios.

/// Runs one scenario command.
pub fn Fn(
	Land_Root: &Path,

	Scenario: Option<&str>,

	Scenario_Schema: bool,

	Output: Option<&Path>,

	DryRun: bool,

	Arguments: &BBTreeMap<String, String>,

	Bypass_Cache: bool,
) -> ErrorResultType<()> {
	if Scenario_Schema {
		let Text = Schema::JSON();

		if let Some(At) = Output {
			Hosted::File::Writes::WriteAtomic::Fn(At, &Text)
				.map_err(RuntimeErrorEnum::Refused)?;
		}

		print!("{Text}");

		return Ok(());
	}

	let Some(ID) = Scenario else {
		return Err(RuntimeErrorEnum::Refused(String::from(
			"Test --Scenario needs a built-in scenario ID or a TOML scenario path",
		)));
	};

	let Result = Runner::Entry::Run_With_Mode::Fn(
		Land_Root,
		ID,
		DryRun,
		Arguments,
		Bypass_Cache,
	)
	.map_err(RuntimeErrorEnum::Refused)?;

	print!("{}", Report::Markdown(&Result.Report));

	if let Some(At) = Output {
		Report::Write(&Result.Report, At).map_err(RuntimeErrorEnum::Refused)?;

		if let Some(Parity) = Result.Artifacts.get("parity_report") {
			if !Arguments.contains_key("parity_output") {
				let Parity_Path = At.with_extension("parity.json");

				let mut Text =
					serde_json::to_string_pretty(Parity).map_err(|Error| {
						RuntimeErrorEnum::Refused(format!(
							"parity report JSON: {Error}"
						))
					})?;

				Text.push('\n');

				Hosted::File::Writes::WriteAtomic::Fn(&Parity_Path, &Text)
					.map_err(RuntimeErrorEnum::Refused)?;
			}
		}

		if let Some(Outcomes) = Result.Artifacts.get("outcomes") {
			let Outcomes_Path = At.with_extension("outcomes.json");

			let mut Text =
				serde_json::to_string_pretty(Outcomes).map_err(|Error| {
					RuntimeErrorEnum::Refused(format!("outcome JSON: {Error}"))
				})?;

			Text.push('\n');

			Hosted::File::Writes::WriteAtomic::Fn(&Outcomes_Path, &Text)
				.map_err(RuntimeErrorEnum::Refused)?;
		}
	}

	if Result.Report.Verdict == Verdict::Pass {
		Ok(())
	} else {
		Err(RuntimeErrorEnum::Refused(format!(
			"scenario {} failed: {} failed, {} errored of {} steps",
			Result
				.Report
				.Scenario
				.as_ref()
				.map(|Value| Value.ID.as_str())
				.unwrap_or(ID),
			Result.Report.Summary.Failed,
			Result.Report.Summary.Errored,
			Result.Report.Summary.Total
		)))
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use super::{Report, Report::Verdict, Runner, Schema};
