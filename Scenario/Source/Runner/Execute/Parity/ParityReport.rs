//! # Scenario::Runner::Execute::Parity::ParityReport: assemble the production-parity plan report artifact
//!
//! ## Contract
//!
//! - `Fn`: Builds the plan-only parity report from the stored environment,
//!   gate, located log, package/extension values and binding gate, stores the
//!   `parity_report` artifact, writes the optional `output`/`parity_output`
//!   JSON and returns `Pass` only when validation passed and any required
//!   binding passed.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Parity`; the parent module owns
//!   the shared contract.

/// Assemble the production-parity plan report artifact.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	let Generated_At = State.Generated_At.clone();

	let Environment = State.Environment.clone().unwrap_or_default();

	let Mode = Arg_Or(Step, Context, "extension_mode", "snapshot");

	let Validation = match &State.Gate {
		Some(Gate) => {
			ProductionParity::Validation_JSON(Gate, &Environment, &Mode)
		},

		None => Value::Null,
	};

	let Extension_Host_Log = match &State.Located {
		Some(Located) => {
			match &Located.Selected {
				Some(Entry) => {
					serde_json::to_value(Entry).unwrap_or(Value::Null)
				},

				None => {
					serde_json::json!({
						"exists": false,
						"path": Located.Candidates.first(),
					})
				},
			}
		},

		None => Value::Null,
	};

	let Validation_Pass =
		State.Gate.as_ref().map(|Gate| Gate.Pass).unwrap_or(false);

	let Expected_SHA256 = Arg(Step, Context, "expect_sha256")
		.filter(|Value| !Value.trim().is_empty());

	let Expected_PID = match Arg(Step, Context, "expect_pid")
		.filter(|Value| !Value.trim().is_empty())
	{
		Some(Text) => {
			match Text.trim().parse::<u32>() {
				Ok(Value) => Some(Value),

				Err(_) => {
					return Error(format!(
						"parity-report expect_pid `{Text}` is not a process id"
					));
				},
			}
		},

		None => None,
	};

	let Expected_Extension_Root = Arg(Step, Context, "extension_root")
		.filter(|Value| !Value.trim().is_empty());

	let Process_ID = match Arg(Step, Context, "process_id")
		.filter(|Value| !Value.trim().is_empty())
	{
		Some(Text) => {
			match Text.trim().parse::<u32>() {
				Ok(Value) => Some(Value),

				Err(_) => {
					return Error(format!(
						"parity-report process_id `{Text}` is not a process id"
					));
				},
			}
		},

		None => None,
	};

	let Require_Binding =
		Arg_Or(Step, Context, "require_binding", "false") == "true";

	let Require_Launch =
		Arg_Or(Step, Context, "require_launch", "false") == "true";

	let Package_Value = State.Package.clone().unwrap_or(Value::Null);

	let Extension_Value =
		State.Extensions.clone().unwrap_or(Value::Null);

	let Binding_Gate = ProductionParity::Binding::Evaluate(
		&Package_Value,
		&Extension_Value,
		&ProductionParity::Binding::Request {
			Expected_SHA256,
			Expected_PID,
			Expected_Extension_Root,
			Require_Prettier: Arg_Or(
				Step,
				Context,
				"require_prettier",
				"true",
			) != "false",
			Require_Launch,
			Process_ID,
		},
	);

	let Binding_Pass = Binding_Gate.Pass;

	let Report_Value = serde_json::json!({
		"extensionHostLog": Extension_Host_Log,
		"extensionSource": Extension_Value,
		"gate": {
			"note": "Plan only: no Mountain.exe was launched, no user state was touched, and no gate was evaluated. Run --launch for a real gate report.",
			"pass": Value::Null,
		},
		"generatedAt": Generated_At,
		"lane": ProductionParity::LANE,
		"launchEnvironment": Environment,
		"launchEnvironmentValidation": Validation,
		"launchExecuted": false,
		"limitations": ProductionParity::Limitations(),
		"mode": "plan",
		"package": Package_Value,
		"packageBinding": Binding_Gate.Value,
		"plannedRun": State.Planned_Run.clone().unwrap_or(Value::Null),
		"schema": ProductionParity::SCHEMA,
	});

	State
		.Artifacts
		.insert(String::from("parity_report"), Report_Value.clone());

	if let Some(Output) = Arg(Step, Context, "output")
		.filter(|Value| !Value.is_empty())
		.or_else(|| Context.Overrides.get("parity_output").cloned())
	{
		let mut Text = serde_json::to_string_pretty(&Report_Value)
			.unwrap_or_else(|_| String::from("{}"));

		Text.push('\n');

		if let Err(Error_Text) =
			Hosted::File::WriteAtomic::Fn(Path::new(&Output), &Text)
		{
			return Error(Error_Text);
		}
	}

	let Detail = format!(
		"schema={} launchExecuted=false validationPass={} bindingPass={}",
		ProductionParity::SCHEMA,
		Validation_Pass,
		Binding_Pass
	);

	if Validation_Pass && (!Require_Binding || Binding_Pass) {
		Pass(Detail)
	} else {
		Fail(Detail)
	}
}

use std::path::Path;

use serde_json::Value;

use crate::Model::Step;
use crate::ProductionParity;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Fail::Fn as Fail;
use crate::Runner::Outcome::Pass::Fn as Pass;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
