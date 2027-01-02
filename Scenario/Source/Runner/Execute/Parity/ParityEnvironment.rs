//! # Scenario::Runner::Execute::Parity::ParityEnvironment: build and validate the production-parity launch environment
//!
//! ## Contract
//!
//! - `Fn`: Builds the production-parity environment for the workspace and
//!   extension root/mode, validates it, stores the environment and gate and
//!   returns `Pass` when the gate passes.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Parity`; the parent module owns
//!   the shared contract.

/// Build and validate the production-parity launch environment.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	let Mode = Arg_Or(Step, Context, "extension_mode", "snapshot");

	let Run_Dir = Run_Directory(State, Context);

	let Workspace =
		Arg(Step, Context, "workspace").unwrap_or_else(|| {
			Run_Dir.join("workspace").display().to_string()
		});

	let Snapshot = Mode == "snapshot";

	let Extension_Root =
		Arg(Step, Context, "extension_root").or_else(|| {
			if Snapshot {
				Some(
					Run_Dir
						.join("profile-snapshot")
						.join("extensions")
						.display()
						.to_string(),
				)
			} else {
				None
			}
		});

	match ProductionParity::Environment::Build(
		&Workspace,
		Extension_Root.as_deref(),
		&Mode,
	) {
		Ok(Environment) => {
			let Gate = ProductionParity::Environment::Validate(
				&Environment,
				&Mode,
			);

			let Detail = serde_json::to_string(&serde_json::json!({
				"environment": Environment,
				"failed": Gate.Failed,
				"pass": Gate.Pass,
			}))
			.unwrap_or_else(|_| String::from("{}"));

			let Passed = Gate.Pass;

			State.Observations.insert(
				Arg_Or(Step, Context, "observation", "environment"),
				serde_json::json!({
					"environment": &Environment,
					"failed": &Gate.Failed,
					"pass": Gate.Pass,
				}),
			);

			State.Environment = Some(Environment);

			State.Gate = Some(Gate);

			if Passed { Pass(Detail) } else { Fail(Detail) }
		},

		Err(Error_Text) => Error(Error_Text),
	}
}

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
use crate::Runner::Step::Path::Run_Directory::Fn as Run_Directory;
