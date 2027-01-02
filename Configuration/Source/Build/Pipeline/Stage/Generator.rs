//! # Build::Pipeline::Stage::Generator: Readable semantic generator identity
//! (never a binary stamp).

impl super::Enum {
	/// Readable semantic generator identity (never a binary stamp).
	pub fn Generator(&self) -> String {
		match self {
			Self::RestInspectFact => {
				Rest::CLI::Run::Inspect::Fact::Stage::Stage_Generator()
			},

			Self::Gate => crate::Gate::Stage::Generator(),


			_ => format!("Maintain.Pipeline.{}@1", self.ID()),
		}
	}
}
