//! # CLI::Run::Operations::Test: Run the crate's tests, scan telemetry, or run a scenario.
//!
//! ## Contract
//!
//! - `Fn(<Check>, <DryRun>, <Telemetry>, <Target>, <Scenario>,
//!   <Scenario_Schema>, <Output>, <Scenario_Argument>) -> Type<()>`: the `Test`
//!   verb: Run the crate's tests, scan built output for telemetry, run one
//!   declarative scenario (`Test::Scenario::Command::Fn`), or emit the typed
//!   scenario JSON Schema (`--Scenario-Schema`).
//! - A `--Scenario` or `--Scenario-Schema` request takes precedence over
//!   `--Telemetry`; otherwise the existing `--Check`/`--DryRun` cargo path is
//!   unchanged.
//! - `Scenario_Argument` entries are `Key=Value` context overrides; an entry
//!   without `=` is refused.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run the crate's tests, scan built output for telemetry, or run a scenario.
pub fn Fn(
	Check:bool,

	DryRun:bool,

	Telemetry:bool,

	Target:Vec<String>,

	Scenario:Option<String>,

	Scenario_Schema:bool,

	Output:Option<std::path::PathBuf>,

	Scenario_Argument:Vec<String>,
) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	if Scenario_Schema || Scenario.is_some() {
		let mut Overrides = BTreeMap::new();

		for Entry in Scenario_Argument {
			let Some((Key, Value)) = Entry.split_once('=') else {
				return Err(Enum::Refused(format!(
					"--Scenario-Argument `{Entry}` must be Key=Value"
				)));
			};

			Overrides.insert(Key.to_string(), Value.to_string());
		}

		return crate::Test::Scenario::Command::Fn(
			&LandRoot,
			Scenario.as_deref(),
			Scenario_Schema,
			Output.as_deref(),
			DryRun,
			&Overrides,
		);
	}

	match Telemetry {
		true => crate::Test::Telemetry::Fn(&LandRoot, &Target, DryRun),

		false => crate::Test::Run::Fn(&LandRoot, Check, DryRun),
	}
}

use std::collections::BTreeMap;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Root;
