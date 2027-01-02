//! # Build::Pipeline::Stage::Container: Canonical Container row projection of
//! this stage descriptor (Container<BuildStageKind>): the typed, procedurally
//! feedable form of the descriptor for generators, gates and projections.

impl super::Enum {
	/// Canonical Container row projection of this stage descriptor
	/// (Container<BuildStageKind>): the typed, procedurally feedable form of
	/// the descriptor for generators, gates and projections.
	pub fn Container(&self) -> Common::Notice::Container<BuildStageKind> {
		let Descriptor = self.Descriptor();

		let Row = StageRow {
			ID: Descriptor.ID.to_string(),

			Label: Descriptor.Label.to_string(),

			Owner: Descriptor.Owner.to_string(),

			Command: Descriptor.Command.to_string(),

			Green: Descriptor.Green.to_string(),

			Red: Descriptor.Red.to_string(),

			Order: self.Order(),

			Dependencies: Descriptor
				.Dependencies
				.iter()
				.map(|Each| Each.ID().to_string())
				.collect(),

			Inputs: Descriptor
				.Inputs
				.iter()
				.map(|Each| Each.to_string())
				.collect(),

			Outputs: Descriptor
				.Outputs
				.iter()
				.map(|Each| Each.to_string())
				.collect(),

			Owner_Inputs: Descriptor
				.Owner_Inputs
				.iter()
				.map(|Each| Each.to_string())
				.collect(),

			Generator: self.Generator(),
		};

		Common::Notice::Container::<BuildStageKind>::From_Body(
			format!("build.stage.{}", Descriptor.ID),
			Row,
		)
	}
}

use crate::Build::Pipeline::{
	StageRow::{
		BuildStageKind as BuildStageKind,
		Struct as StageRow,
	},
};
