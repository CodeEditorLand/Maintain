//! # Scenario::Runner::Step::Input::Argument_Or: Reads a step argument or a default.
//!
//! ## Contract
//!
//! - `Fn`: Reads a step argument or a default.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Input`; the parent module owns the
//!   shared contract.

/// Reads a step argument or a default.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, Key: &str, Default: &str) -> String {
	Arg(Step, Context, Key).unwrap_or_else(|| Default.to_string())
}

use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Step::Input::Argument::Fn as Arg;
