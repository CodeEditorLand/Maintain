//! # Build::Coordinator::Session::Run_State: state of one active run owned by the session actor

/// One active run owned by the session actor.
pub(super) struct Struct {
	pub(super) Run: u64,

	pub(super) Generation: u64,

	pub(super) Plan_Key: String,

	pub(super) Plan: Arc<Plan>,

	pub(super) Mode: Run_Mode,

	pub(super) Token: Cancel_Token,

	pub(super) Stages: Vec<Stage_State>,

	pub(super) Ops: Vec<Option<RequestKey>>,

	pub(super) Details: Vec<Option<String>>,

	pub(super) Durations: Vec<Option<u64>>,

	pub(super) Current: usize,

	pub(super) Current_Op: Option<RequestKey>,

	pub(super) Stage_Started: Option<Duration>,

	pub(super) Started: Duration,

	pub(super) Outcome: Run_Outcome,

	pub(super) Message: Option<String>,

	pub(super) Waiters: Vec<oneshot::Sender<Result<Report, Run_Error>>>,
}

pub mod View;

use std::{sync::Arc, time::Duration};

use ::Reactor::RequestKey;
use tokio::sync::oneshot;

use crate::Build::Coordinator::{
    Outcome::{Error::Struct as Run_Error, Report::Struct as Report},
    Plan::{Cancel_Token::Struct as Cancel_Token, Struct as Plan},
    Vocabulary::{
        Run_Mode::Enum as Run_Mode,
        Run_Outcome::Enum as Run_Outcome,
        Stage_State::Enum as Stage_State,
    },
};
