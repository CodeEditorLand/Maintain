//! # Scenario::Runner::Step::Assertion::Argument: Parses the optional `assertions` JSON argument of one step.
//!
//! ## Contract
//!
//! - `Fn`: Parses the optional `assertions` JSON argument of one step.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Assertion`; the parent module owns
//!   the shared contract.

/// Parses the optional `assertions` JSON argument of one step.
pub(in crate::Runner) fn Fn(
	Step: &Step,

	Context: &Context,
) -> Result<Option<Vec<Assertion::Rule::Enum>>, String> {
	match Arg(Step, Context, "assertions") {
		Some(Text) if !Text.trim().is_empty() => {
			Assertion::Parse_List::Fn(&Text).map(Some)
		},

		_ => Ok(None),
	}
}

use crate::{
	Assertion,
	Model::Step,
	Runner::{Context::Struct as Context, Step::Input::Argument::Fn as Arg},
};
