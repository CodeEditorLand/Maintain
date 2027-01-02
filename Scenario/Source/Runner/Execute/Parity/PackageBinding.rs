//! # Scenario::Runner::Execute::Parity::PackageBinding: evaluate the package/extension/launch binding gate
//!
//! ## Contract
//!
//! - `Fn`: Inspects the package directory and extension root, folds launch
//!   evidence into the package value, evaluates the production-parity binding
//!   gate with the expected SHA-256/PID/extension root/process ID and require
//!   flags, records the observation and applies the optional typed assertions.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Parity`; the parent module owns
//!   the shared contract.

/// Evaluate the package/extension/launch binding gate.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	let Package_Directory = Arg(Step, Context, "package_directory")
		.map(PathBuf::from)
		.unwrap_or_else(|| Context.Package_Directory());

	let Extension_Root = Arg(Step, Context, "extension_root")
		.map(PathBuf::from)
		.or_else(|| {
			State
				.Launched
				.as_ref()
				.and_then(|Launched| Launched.Extension_Root.clone())
		})
		.or_else(|| State.Extension_Root.clone())
		.unwrap_or_else(|| Context.Extension_Source());

	let Package_Value =
		ProductionParity::Inspect_Package(&Package_Directory);

	let Extension_Value =
		ProductionParity::Read_Extension_Directory(&Extension_Root);

	let Launch_Evidence = match State.Launched.as_ref() {
		Some(Launched) => {
			serde_json::json!({
				"executablePath": Launched.Executable_Path.display().to_string(),
				"executableSHA256": &Launched.Executable_SHA256,
				"extensionRoot": Launched.Extension_Root.as_ref().map(|Value| Value.display().to_string()),
				"launchExecuted": Launched.Launch_Executed,
				"packageDirectory": Launched.Package_Directory.display().to_string(),
				"pid": Launched.PID,
				"processID": Launched.PID,
				"workspace": Launched.Workspace.display().to_string(),
			})
		},

		None => {
			serde_json::json!({
				"launchExecuted": false,
				"processID": Value::Null,
			})
		},
	};

	let mut Package_With_Launch = Package_Value.clone();

	if let Some(Object) = Package_With_Launch.as_object_mut() {
		Object.insert(
			String::from("launchExecuted"),
			Launch_Evidence
				.get("launchExecuted")
				.cloned()
				.unwrap_or(Value::Bool(false)),
		);

		Object.insert(
			String::from("processID"),
			Launch_Evidence
				.get("processID")
				.cloned()
				.unwrap_or(Value::Null),
		);
	}

	let Expected_SHA256 = Arg(Step, Context, "expected_sha256")
		.filter(|Text| !Text.trim().is_empty())
		.or_else(|| {
			Package_With_Launch
				.get("build")
				.and_then(|Build| Build.get("declaredExecutableSHA256"))
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.map(str::to_string)
		})
		.or_else(|| {
			Package_With_Launch
				.get("executableSHA256")
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.map(str::to_string)
		});

	let Expected_PID = match Arg(Step, Context, "expected_pid")
		.filter(|Text| !Text.trim().is_empty())
	{
		Some(Text) => {
			match Text.trim().parse::<u32>() {
				Ok(Value) => Some(Value),

				Err(_) => {
					return Error(format!(
						"package-binding expected_pid `{Text}` is not a process id"
					));
				},
			}
		},

		None => State.Launched.as_ref().map(|Launched| Launched.PID),
	};

	let Expected_Extension_Root =
		Arg(Step, Context, "expected_extension_root")
			.filter(|Text| !Text.trim().is_empty())
			.or_else(|| {
				State.Launched.as_ref().and_then(|Launched| {
					Launched
						.Extension_Root
						.as_ref()
						.map(|Value| Value.display().to_string())
				})
			})
			.or_else(|| {
				State
					.Extension_Root
					.as_ref()
					.map(|Value| Value.display().to_string())
			})
			.or_else(|| Some(Extension_Root.display().to_string()));

	let Process_ID = match Arg(Step, Context, "process_id")
		.filter(|Text| !Text.trim().is_empty())
	{
		Some(Text) => {
			match Text.trim().parse::<u32>() {
				Ok(Value) => Some(Value),

				Err(_) => {
					return Error(format!(
						"package-binding process_id `{Text}` is not a process id"
					));
				},
			}
		},

		None => State.Launched.as_ref().map(|Launched| Launched.PID),
	};

	let Require_Launch =
		Arg_Or(Step, Context, "require_launch", "false") == "true";

	let Gate = ProductionParity::Binding::Evaluate(
		&Package_With_Launch,
		&Extension_Value,
		&ProductionParity::Binding::Request {
			Expected_SHA256,

			Expected_PID,

			Expected_Extension_Root,

			Require_Prettier: Arg_Or(
				Step,
				Context,
				"require_prettier",
				"false",
			) == "true",

			Require_Launch,

			Process_ID,
		},
	);

	let Observation = serde_json::json!({
		"binding": &Gate.Value,
		"extension": &Extension_Value,
		"failed": &Gate.Failed,
		"launch": &Launch_Evidence,
		"package": &Package_With_Launch,
		"pass": Gate.Pass,
	});

	let Observation_Name =
		Arg_Or(Step, Context, "observation", "package-binding");

	State
		.Observations
		.insert(Observation_Name.clone(), Observation.clone());

	State.Package = Some(Package_With_Launch);

	State.Extensions = Some(Extension_Value);

	let Detail = Truncate_Text(&Observation.to_string(), 600);

	Apply_Assertions(
		Step,
		Context,
		State,
		&Observation,
		Some(&Observation_Name),
		Gate.Pass,
		&Detail,
	)
}

use std::path::PathBuf;

use serde_json::Value;

use crate::Model::Step;
use crate::ProductionParity;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Assertion::Apply::Fn as Apply_Assertions;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Truncate_Text::Fn as Truncate_Text;
