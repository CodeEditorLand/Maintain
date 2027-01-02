//! # Build::Pipeline::Stage::All: Every semantic stage in declaration order.

impl super::Enum {
	/// Every semantic stage in declaration order.
	pub const fn All() -> &'static [Stage] { All_Stages }
}

use crate::Build::Pipeline::{
	Stage::{
		All_Stages::Const as All_Stages,
		Enum as Stage,
	},
};
