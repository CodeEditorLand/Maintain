//! # Build::Coordinator::Protocol::Command: typed commands accepted by the session actor

/// Typed commands accepted by the session actor.
pub enum Enum {
	Run {
		Plan: Arc<Plan>,

		Key: String,

		Mode: Run_Mode,

		Reply: oneshot::Sender<Result<Report, Run_Error>>,
	},

	Cancel {
		Op: RequestKey,

		Reply: oneshot::Sender<bool>,
	},

	Cancel_All {
		Reply: oneshot::Sender<usize>,
	},

	Invalidate {
		Reply: oneshot::Sender<u64>,
	},

	/// Internal completion routed from the forwarding proactor.
	Completed(Completion<String, String>),

	/// Internal graceful shutdown sent by the last external handle.
	Shutdown,
}

use std::sync::Arc;

use ::Reactor::{Completion, RequestKey};

use tokio::sync::oneshot;

use crate::Build::Coordinator::{
	Outcome::{Error::Struct as Run_Error, Report::Struct as Report},
	Plan::Struct as Plan,
	Vocabulary::Run_Mode::Enum as Run_Mode,
};
