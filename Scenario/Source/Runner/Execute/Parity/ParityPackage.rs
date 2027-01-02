//! # Scenario::Runner::Execute::Parity::ParityPackage: inspect the packaged app directory
//!
//! ## Contract
//!
//! - `Fn`: Inspects the package directory (default
//!   `Context.Package_Directory`), records the package observation and stores
//!   the package value.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Parity`; the parent module owns
//!   the shared contract.

/// Inspect the packaged app directory.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	let Directory =
		Arg(Step, Context, "directory").unwrap_or_else(|| {
			Context.Package_Directory().display().to_string()
		});

	let Package =
		ProductionParity::Inspect_Package(Path::new(&Directory));

	let Detail = serde_json::to_string(&serde_json::json!({
		"builtinGitPresent": Package.get("builtinGitPresent"),
		"directory": Package.get("directory"),
		"executableExists": Package.get("executableExists"),
	}))
	.unwrap_or_else(|_| String::from("{}"));

	State.Observations.insert(
		Arg_Or(Step, Context, "observation", "package"),
		Package.clone(),
	);

	State.Package = Some(Package);

	Pass(Detail)
}

use std::path::Path;

use crate::Model::Step;
use crate::ProductionParity;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Pass::Fn as Pass;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
