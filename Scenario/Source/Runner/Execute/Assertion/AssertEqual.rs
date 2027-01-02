//! # Scenario::Runner::Execute::Assertion::AssertEqual: compare two step arguments for equality
//!
//! ## Contract
//!
//! - `Fn`: Compares the `left` and `right` string arguments: equal values pass
//!   with the equal value, different values fail showing both sides.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Assertion`; the parent module owns
//!   the shared contract.

/// Compare two step arguments for equality.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context) -> Outcome {
	let Left = Arg_Or(Step, Context, "left", "");

	let Right = Arg_Or(Step, Context, "right", "");

	if Left == Right {
		Pass(format!("equal: {Left}"))
	} else {
		Fail(format!("left `{Left}` != right `{Right}`"))
	}
}

use crate::{
	Model::Step,
	Runner::{
		Context::Struct as Context,
		Outcome::{Fail::Fn as Fail, Pass::Fn as Pass, Struct as Outcome},
		Step::Input::Argument_Or::Fn as Arg_Or,
	},
};
