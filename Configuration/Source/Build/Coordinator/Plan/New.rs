//! # Build::Coordinator::Plan::New: build a plan from ordered stage rows

impl super::Struct {
	/// Build a plan from ordered stage rows.
	pub fn New(Stages: Vec<Stage_Spec>) -> Self { Plan { Stages } }
}

use super::{Stage_Spec::Struct as Stage_Spec, Struct as Plan};
