//! # Build::Coordinator::Plan::Single: build a one-stage plan

impl super::Struct {
	/// Build a one-stage plan.
	pub fn Single(Kind: Stage_Kind, Name: impl Into<String>) -> Self {
		Plan { Stages: vec![Stage_Spec::New(Kind, Name)] }
	}
}

use super::{Stage_Spec::Struct as Stage_Spec, Struct as Plan};

use crate::Build::Coordinator::Vocabulary::Stage_Kind::Enum as Stage_Kind;
