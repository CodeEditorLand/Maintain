//! # Build::Pipeline::Report::Ran: Outcomes whose stage body ran.

impl super::Struct {
	/// Outcomes whose stage body ran.
	pub fn Ran(&self) -> Vec<&Stage_Outcome> {
		self.Stages.iter().filter(|Each| Each.Status == Status::Ran).collect()
	}
}

use crate::Build::Pipeline::{
	Stage_Outcome::Struct as Stage_Outcome,
	Status::Enum as Status,
};
