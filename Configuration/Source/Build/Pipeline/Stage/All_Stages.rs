//! # Build::Pipeline::Stage::All_Stages: Every semantic stage in declaration
//! order (the DAG tie-break order).

/// Every semantic stage in declaration order (the DAG tie-break order).
pub(crate) const Const: &[Stage] = &[
	Stage::RestInspectFact,
	Stage::OrderCheck,
	Stage::Facts,
	Stage::Codegen,
	Stage::Derivations,
	Stage::StateAuthorityPublish,
	Stage::RegistryProjectionPublish,
	Stage::StoreCompact,
	Stage::Gate,
	Stage::Manual,
];

use crate::Build::Pipeline::{
	Stage::Enum as Stage,
};
