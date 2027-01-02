//! # Build::Coordinator::Session::Owner::ImplReactor: Reactor trait implementation

impl ReactorTrait for super::Struct {
	type Command = Command;

	type Event = Event;

	fn handle(&mut self, Message: Command, out: &mut Outbox<Event>) {
		match Message {
			Command::Run { Plan, Key, Mode, Reply } => {
				self.Run(Plan, Key, Mode, Reply, out);
			},

			Command::Cancel { Op, Reply } => {
				self.Cancel(Op, Reply);
			},

			Command::Cancel_All { Reply } => {
				self.Cancel_All(Reply);
			},

			Command::Invalidate { Reply } => {
				self.Generation += 1;

				let Generation = self.Generation;

				let Superseded = self.Supersede(
					"build run superseded by invalidation",
					Record_Kind::Invalidated,
					Run_Outcome::Invalidated,
					Error_Kind::Invalidated,
					out,
				);

				out.push(Event::Invalidated { Generation, Superseded });

				self.Publish();

				let _ = Reply.send(Generation);
			},

			Command::Completed(Completion { key: Op, outcome: Outcome }) => {
				self.On_Completed(Op, Outcome, out);
			},

			Command::Shutdown => {
				if self.Closed {
					return;
				}

				self.Closed = true;

				self.Generation += 1;

				let Cancelled = self.Supersede(
					"build coordinator is shutting down",
					Record_Kind::Invalidated,
					Run_Outcome::Invalidated,
					Error_Kind::Invalidated,
					out,
				);

				// Drop the runtime handle and the forwarding proactor so the
				// completion mailbox closes and the forward task ends.
				self.Operations.take();

				if let Some(Task) = self.Forward_Task.take() {
					Task.abort();
				}

				// Release the stored self-handle clone; the last external
				// handle already dropped before sending Shutdown.
				let Own = Slot_Lock(&self.Actor_Slot).take();

				drop(Own);

				out.push(Event::Shutdown { Cancelled });

				self.Publish();
			},
		}
	}
}

use ::Reactor::{
    Actor::{Outbox, Reactor as ReactorTrait},
    Completion,
};

use crate::Build::Coordinator::{
    Protocol::{Command::Enum as Command, Event::Enum as Event},
    Session::Slot_Lock::Fn as Slot_Lock,
    Vocabulary::{
        Error_Kind::Enum as Error_Kind,
        Record_Kind::Enum as Record_Kind,
        Run_Outcome::Enum as Run_Outcome,
    },
};
