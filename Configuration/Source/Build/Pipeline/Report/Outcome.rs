//! # Build::Pipeline::Report::Outcome: The outcome of one stage when it was
//! selected.

impl super::Struct {
	/// The outcome of one stage when it was selected.
	pub fn Outcome(&self, Node: Stage) -> Option<&Stage_Outcome> {
		self.Stages.iter().find(|Each| Each.Stage == Node)
	}
}

use crate::Build::Pipeline::{
	Stage::Enum as Stage,
	Stage_Outcome::Struct as Stage_Outcome,
};
