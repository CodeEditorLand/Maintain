//! # Build::Pipeline::Stage::Dependencies: The semantic stages that must run
//! before this one.

impl super::Enum {
	/// The semantic stages that must run before this one.
	pub fn Dependencies(&self) -> &'static [Stage] {
		self.Descriptor().Dependencies
	}
}

use crate::Build::Pipeline::{
	Stage::Enum as Stage,
};
