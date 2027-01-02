//! # Build::Pipeline::Stage_Result::New: One successful stage result.

impl super::Struct {
	/// One successful stage result.
	pub fn New(Changed: bool, Detail: impl Into<String>) -> Self {
		Stage_Result { Changed, Detail: Detail.into() }
	}
}

use crate::Build::Pipeline::{
	Stage_Result::Struct as Stage_Result,
};
