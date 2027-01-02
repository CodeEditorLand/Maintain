//! # Build::Coordinator::Entry::Launch: startup shared by Start and Start_With_Clock

pub(super) fn Fn(
	Options: Options,

	Clock: Arc<dyn Hosted::Time::Clock>,

	Runner: Runner,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	let Options = Options.Normalized();

	let View: Latest<Arc<Snapshot>> = Latest::new(Arc::new(Snapshot {
		Generation: 0,
		Active: None,
		Last: None,
		Closed: false,
		Counters: Counters::default(),
		Ledger: Vec::new(),
		Ledger_Dropped: 0,
		Runtime: None,
	}));

	let Slot: Actor_Slot = Arc::new(Mutex::new(None));

	let Slot_For_Sink = Arc::clone(&Slot);

	let (Operations, Forward_Task) =
		spawn_operations::<String, String, Forward, _>(
			Forward,
			Options.Completion_Capacity,
			Options.Max_In_Flight,
			move |Completion| {
				let Target = Slot_Lock(&Slot_For_Sink).clone();

				let Some(Actor) = Target else {
					return;
				};

				let Retry = Actor.clone();

				match Actor.try_send(Command::Completed(Completion)) {
					Ok(()) => {},

					Err(tokio::sync::mpsc::error::TrySendError::Full(
						Pending,
					)) => {
						// At most `Max_In_Flight` completions can need this
						// bounded fallback: each in-flight operation settles
						// exactly once.
						let _ = Hosted::Execution::Spawn::Owned(
							Hosted::Execution::Lane::ExecutionLane::Background,
							async move {
								let _ = Retry.send(Pending).await;
							},
						);
					},

					Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
					},
				}
			},
		);

	let (Actor, _Runner) = spawn(
		Owner {
			Options: Options.clone(),
			Clock,
			Runner,
			Operations: Some(Operations),
			Forward_Task: Some(Forward_Task),
			Actor_Slot: Arc::clone(&Slot),
			View: View.clone(),
			Active: None,
			Last: None,
			Next_Run: 0,
			Generation: 0,
			Ledger: Ring::new(Options.Ledger),
			Counters: Counters::default(),
			Closed: false,
		},
		Options.Capacity,
		Sink,
	);

	*Slot_Lock(&Slot) = Some(Actor.clone());

	Handle { Inner: Arc::new(Handle_Inner { Actor, View }) }
}

use std::sync::{Arc, Mutex};

use ::Reactor::{Actor::spawn, Latest, Ring, spawn_operations};

use crate::Build::Coordinator::{
    Handle::{Inner::Struct as Handle_Inner, Struct as Handle},
    Plan::Runner::Type as Runner,
    Protocol::{Command::Enum as Command, Event::Enum as Event},
    Session::{
        Actor_Slot::Type as Actor_Slot,
        Forward::Struct as Forward,
        Owner::Struct as Owner,
        Slot_Lock::Fn as Slot_Lock,
    },
    View::{
        Counters::Struct as Counters,
        Options::Struct as Options,
        Snapshot::Struct as Snapshot,
    },
};
