//! # Scenario::Runner::Execute::Parity::ParityExtension: inspect the extension directory
//!
//! ## Contract
//!
//! - `Fn`: Reads the extension directory (default `State.Extension_Root` or
//!   `Context.Extension_Source`), records the extension observation and stores
//!   the extension value.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Parity`; the parent module owns
//!   the shared contract.

/// Inspect the extension directory.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	let Default_Directory = State
		.Extension_Root
		.as_ref()
		.map(|Value| Value.display().to_string())
		.unwrap_or_else(|| {
			Context.Extension_Source().display().to_string()
		});

	let Directory =
		Arg(Step, Context, "directory").unwrap_or(Default_Directory);

	let Evidence = ProductionParity::Read_Extension_Directory(
		Path::new(&Directory),
	);

	let Count = Evidence
		.get("extensionDirectories")
		.and_then(Value::as_array)
		.map(Vec::len)
		.unwrap_or(0);

	let Detail = serde_json::to_string(&serde_json::json!({
		"directory": Evidence.get("directory"),
		"exists": Evidence.get("exists"),
		"extensionCount": Count,
		"prettierExtensionPresent": Evidence.get("prettierExtensionPresent"),
	}))
	.unwrap_or_else(|_| String::from("{}"));

	State.Observations.insert(
		Arg_Or(Step, Context, "observation", "extension"),
		Evidence.clone(),
	);

	State.Extensions = Some(Evidence);

	Pass(Detail)
}

use std::path::Path;

use serde_json::Value;

use crate::Model::Step;
use crate::ProductionParity;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Pass::Fn as Pass;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
