//! # Build::Coordinator::Session::Owner::View::Stale_Completion: record a completion no live run or generation owns

impl super::super::Struct {
	/// Record a completion that no live run (or no live generation) owns.
	pub(in crate::Build::Coordinator::Session::Owner) fn Stale_Completion(&mut self, Op: RequestKey, out: &mut Outbox<Event>) {
		self.Counters.Stale += 1;

		self.Record(Record {
			Run: 0,
			Generation: self.Generation,
			Plan_Key: String::new(),
			Scope: Record_Scope::Control,
			Stage: None,
			Index: None,
			Name: String::new(),
			Op: Some(Op),
			Outcome: Record_Kind::Stale,
			Detail: Some(String::from(
				"completion for a stale or unknown operation",
			)),
			Duration_Ms: 0,
		});

		out.push(Event::Stale { Op });

		self.Publish();
	}
}

use ::Reactor::{Actor::Outbox, RequestKey};

use crate::Build::Coordinator::{
    Outcome::Record::Struct as Record,
    Protocol::Event::Enum as Event,
    Vocabulary::{
        Record_Kind::Enum as Record_Kind,
        Record_Scope::Enum as Record_Scope,
    },
};
