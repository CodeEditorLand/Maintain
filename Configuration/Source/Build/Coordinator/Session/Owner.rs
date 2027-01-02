//! # Build::Coordinator::Session::Owner: the single owner of build-stage session state

/// The single owner of build-stage session state.
pub(in crate::Build::Coordinator) struct Struct {
	pub(in crate::Build::Coordinator) Options: Options,

	pub(in crate::Build::Coordinator) Clock: Arc<dyn Hosted::Time::Clock>,

	pub(in crate::Build::Coordinator) Runner: Runner,

	pub(in crate::Build::Coordinator) Operations: Option<Operations<String, String>>,

	pub(in crate::Build::Coordinator) Forward_Task: Option<tokio::task::JoinHandle<()>>,

	pub(in crate::Build::Coordinator) Actor_Slot: Actor_Slot,

	pub(in crate::Build::Coordinator) View: Latest<Arc<Snapshot>>,

	pub(in crate::Build::Coordinator) Active: Option<Run_State>,

	pub(in crate::Build::Coordinator) Last: Option<Run_View>,

	pub(in crate::Build::Coordinator) Next_Run: u64,

	pub(in crate::Build::Coordinator) Generation: u64,

	pub(in crate::Build::Coordinator) Ledger: Ring<Record>,

	pub(in crate::Build::Coordinator) Counters: Counters,

	pub(in crate::Build::Coordinator) Closed: bool,
}

pub mod Completion;

pub mod Command;

pub mod ImplReactor;

pub mod Settlement;

pub mod Stage;

pub mod View;

use std::sync::Arc;

use ::Reactor::{Latest, Operations, Ring};

use crate::Build::Coordinator::{
    Outcome::Record::Struct as Record,
    Plan::Runner::Type as Runner,
    Session::{Actor_Slot::Type as Actor_Slot, Run_State::Struct as Run_State},
    View::{
        Counters::Struct as Counters,
        Options::Struct as Options,
        Run_View::Struct as Run_View,
        Snapshot::Struct as Snapshot,
    },
};
