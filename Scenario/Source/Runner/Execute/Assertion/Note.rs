//! # Scenario::Runner::Execute::Assertion::Note: return the step's note text as a pass
//!
//! ## Contract
//!
//! - `Fn`: Reads the `text` argument (or override, or empty) and returns it as
//!   a `Pass` outcome.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Assertion`; the parent module owns
//!   the shared contract.

/// Return the step's note text as a pass.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context) -> Outcome {
	Pass(Arg_Or(Step, Context, "text", ""))
}

use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Pass::Fn as Pass;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
