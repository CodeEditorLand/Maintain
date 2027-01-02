//! # Build::Coordinator::Plan::Invocation: one stage invocation handed to the runner on its blocking worker thread

/// One stage invocation handed to the runner on its blocking worker thread.
#[derive(Clone)]
pub struct Struct {
	pub Run: u64,

	pub Generation: u64,

	pub Plan: Arc<Plan>,

	pub Index: usize,

	pub Stage: Stage_Spec,

	pub Mode: Run_Mode,

	pub Token: Cancel_Token,
}

use std::sync::Arc;

use crate::Build::Coordinator::{
    Plan::{
        Cancel_Token::Struct as Cancel_Token,
        Stage_Spec::Struct as Stage_Spec,
        Struct as Plan,
    },
    Vocabulary::Run_Mode::Enum as Run_Mode,
};
