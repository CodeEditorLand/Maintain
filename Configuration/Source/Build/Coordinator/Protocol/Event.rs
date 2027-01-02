//! # Build::Coordinator::Protocol::Event: typed transition event emitted through the actor outbox

/// Typed transition event emitted through the actor outbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enum {
	Run_Started {
		Run: u64,

		Generation: u64,

		Plan_Key: String,

		Stages: Vec<Stage_Kind>,
	},

	Stage_Started {
		Run: u64,

		Generation: u64,

		Index: usize,

		Kind: Stage_Kind,

		Name: String,

		Op: RequestKey,
	},

	Stage_Settled {
		Run: u64,

		Generation: u64,

		Index: usize,

		Kind: Stage_Kind,

		Name: String,

		Op: Option<RequestKey>,

		Outcome: Record_Kind,

		Duration_Ms: u64,

		Detail: Option<String>,
	},

	Run_Settled {
		Run: u64,

		Generation: u64,

		Outcome: Run_Outcome,

		Duration_Ms: u64,

		Message: Option<String>,
	},

	Coalesced {
		Run: u64,

		Plan_Key: String,
	},

	Rejected {
		Plan_Key: String,

		Reason: Reject_Reason,
	},

	Stale {
		Op: RequestKey,
	},

	Invalidated {
		Generation: u64,

		Superseded: bool,
	},

	Shutdown {
		Cancelled: bool,
	},
}

use ::Reactor::RequestKey;

use crate::Build::Coordinator::Vocabulary::{
    Record_Kind::Enum as Record_Kind,
    Reject_Reason::Enum as Reject_Reason,
    Run_Outcome::Enum as Run_Outcome,
    Stage_Kind::Enum as Stage_Kind,
};
