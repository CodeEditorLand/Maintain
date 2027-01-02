//! # Build::Pipeline::Report::Resumed: Outcomes skipped by a current
//! checkpoint.

impl super::Struct {
	/// Outcomes skipped by a current checkpoint.
	pub fn Resumed(&self) -> Vec<&Stage_Outcome> {
		self.Stages
			.iter()
			.filter(|Each| Each.Status == Status::Resumed)
			.collect()
	}
}

use crate::Build::Pipeline::{
	Stage_Outcome::Struct as Stage_Outcome,
	Status::Enum as Status,
};
