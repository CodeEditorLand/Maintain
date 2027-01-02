//! # Build::Coordinator::Vocabulary::Stage_Kind::From_Legacy_Stage: map one Build::Order legacy stage id to its coordinator lifecycle kind

impl super::Enum {
	/// Map one `Build::Order::Pipeline::Legacy` stage id to its coordinator
	/// lifecycle kind; `None` for Export stages, hooks, semantic Pipeline stage
	/// ids and unknown names. `Run_Legacy` maps the ordered `Build::Order`
	/// stages through this helper; the order itself is never duplicated here.
	pub fn From_Legacy_Stage(ID: &str) -> Option<Self> {
		if ID == crate::Build::Order::Stage_Prepare {
			Some(Stage_Kind::Prepare)
		} else if ID == crate::Build::Order::Stage_Execute {
			Some(Stage_Kind::Execute)
		} else if ID == crate::Build::Order::Stage_Size {
			Some(Stage_Kind::Size)
		} else if ID == crate::Build::Order::Stage_Package {
			Some(Stage_Kind::Package)
		} else {
			None
		}
	}
}

use super::Enum as Stage_Kind;
