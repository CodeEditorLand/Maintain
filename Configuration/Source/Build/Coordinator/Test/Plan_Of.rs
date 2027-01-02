//! # Build::Coordinator::Test::Plan_Of: build a plan from ordered kind and name rows

/// Build a plan from ordered kind and name rows.
pub(super) fn Fn(Stages: &[(Stage_Kind, &str)]) -> Plan {
	Plan::New(
		Stages
			.iter()
			.map(|(Kind, Name)| Stage_Spec::New(Kind.clone(), *Name))
			.collect(),
	)
}

use crate::Build::Coordinator::{
    Plan::{Stage_Spec::Struct as Stage_Spec, Struct as Plan},
    Vocabulary::Stage_Kind::Enum as Stage_Kind,
};
