//! # Build::Pipeline::Stage::Descriptor: The one descriptor row for this stage.

impl super::Enum {
	/// The one descriptor row for this stage.
	pub const fn Descriptor(&self) -> &'static StageDescriptor {
		match self {
			Self::RestInspectFact => &Stage_Descriptors[0],

			Self::OrderCheck => &Stage_Descriptors[1],

			Self::Facts => &Stage_Descriptors[2],

			Self::Codegen => &Stage_Descriptors[3],

			Self::Derivations => &Stage_Descriptors[4],

			Self::StateAuthorityPublish => &Stage_Descriptors[5],

			Self::RegistryProjectionPublish => &Stage_Descriptors[6],


			Self::StoreCompact => &Stage_Descriptors[7],

			Self::Gate => &Stage_Descriptors[8],


			Self::Manual => &Stage_Descriptors[9],
		}
	}
}

use crate::Build::Pipeline::{
	StageDescriptor::{
		Descriptors::Const as Stage_Descriptors,
		Struct as StageDescriptor,
	},
};
