//! # Build::Pipeline::Stage::From_ID: Resolve one semantic stage id
//! (Stage::ID()) to its DAG node.

impl super::Enum {
	/// Resolve one semantic stage id (Stage::ID()) to its DAG node.
	pub fn From_ID(ID: &str) -> Option<Self> {
		All_Stages.iter().copied().find(|Each| Each.ID() == ID)
	}
}

use crate::Build::Pipeline::{
	Stage::All_Stages::Const as All_Stages,
};
