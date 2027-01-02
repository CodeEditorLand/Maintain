//! # Build::Pipeline::Stage::Order: One-based position in the semantic stage
//! declaration order.

impl super::Enum {
	/// One-based position in the semantic stage declaration order.
	pub fn Order(&self) -> u8 {
		All_Stages
			.iter()
			.position(|Each| Each == self)
			.map(|Index| Index as u8 + 1)
			.unwrap_or(0)
	}
}

use crate::Build::Pipeline::{
	Stage::All_Stages::Const as All_Stages,
};
