//! # Build::Pipeline::Stage::Containers: Every semantic stage as a canonical
//! Container row in declaration order.

impl super::Enum {
	/// Every semantic stage as a canonical Container row in declaration order.
	pub fn Containers() -> Vec<Common::Notice::Container<BuildStageKind>> {
		All_Stages.iter().map(|Each| Each.Container()).collect()
	}
}

use crate::Build::Pipeline::{
	Stage::All_Stages::Const as All_Stages,
	StageRow::BuildStageKind as BuildStageKind,
};
