//! # Scenario::Runner::Step::Input::Argument: Reads a step argument, then a context override.
//!
//! ## Contract
//!
//! - `Fn`: Reads a step argument, then a context override.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Input`; the parent module owns the
//!   shared contract.

/// Reads a step argument, then a context override.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, Key: &str) -> Option<String> {
	Step.Argument(Key)
		.map(str::to_string)
		.or_else(|| Context.Overrides.get(Key).cloned())
}

use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
