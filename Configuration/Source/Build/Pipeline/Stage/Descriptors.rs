//! # Build::Pipeline::Stage::Descriptors: Every semantic stage descriptor row
//! in declaration order.

impl super::Enum {
	/// Every semantic stage descriptor row in declaration order.
	pub const fn Descriptors() -> &'static [StageDescriptor] {
		Stage_Descriptors
	}
}

use crate::Build::Pipeline::{
	StageDescriptor::{
		Descriptors::Const as Stage_Descriptors,
		Struct as StageDescriptor,
	},
};
