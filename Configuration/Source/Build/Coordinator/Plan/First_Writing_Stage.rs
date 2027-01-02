//! # Build::Coordinator::Plan::First_Writing_Stage: the first stage that is not read-only

impl super::Struct {
	/// The first stage that is not read-only, if any.
	pub fn First_Writing_Stage(&self) -> Option<&Stage_Spec> {
		self.Stages.iter().find(|Each| !Each.Kind.Is_Read_Only())
	}
}

use super::Stage_Spec::Struct as Stage_Spec;
