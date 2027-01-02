//! # Build::Pipeline::Report::Failed: Outcomes whose stage body failed.

impl super::Struct {
	/// Outcomes whose stage body failed.
	pub fn Failed(&self) -> Vec<&Stage_Outcome> {
		self.Stages
			.iter()
			.filter(|Each| Each.Status == Status::Failed)
			.collect()
	}
}

use crate::Build::Pipeline::{
	Stage_Outcome::Struct as Stage_Outcome,
	Status::Enum as Status,
};
