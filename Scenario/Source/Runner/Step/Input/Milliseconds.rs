//! # Scenario::Runner::Step::Input::Milliseconds: Reads a millisecond timeout argument or a default.
//!
//! ## Contract
//!
//! - `Fn`: Reads a millisecond timeout argument or a default.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Input`; the parent module owns the
//!   shared contract.

/// Reads a millisecond timeout argument or a default.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, Key: &str, Default: u64) -> Duration {
	Duration::from_millis(
		Arg(Step, Context, Key)
			.and_then(|Value| Value.parse::<u64>().ok())
			.unwrap_or(Default),
	)
}

use std::time::Duration;

use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Step::Input::Argument::Fn as Arg;
