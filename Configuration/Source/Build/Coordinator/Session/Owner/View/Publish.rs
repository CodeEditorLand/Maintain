//! # Build::Coordinator::Session::Owner::View::Publish: publish a fresh immutable view after every state transition

impl super::super::Struct {
	/// Publish a fresh immutable view after every state transition.
	pub(in crate::Build::Coordinator::Session::Owner) fn Publish(&self) {
		let Snapshot = Snapshot {
			Generation: self.Generation,

			Active: self
				.Active
				.as_ref()
				.map(|Each| Each.View(self.Clock.Uptime())),

			Last: self.Last.clone(),

			Closed: self.Closed,

			Counters: self.Counters,

			Ledger: self.Ledger.iter().cloned().collect(),

			Ledger_Dropped: self.Ledger.dropped(),

			Runtime: self.Operations.as_ref().map(|Each| Each.metrics()),
		};

		self.View.publish(Arc::new(Snapshot));
	}
}

use std::sync::Arc;

use crate::Build::Coordinator::View::Snapshot::Struct as Snapshot;

use Hosted::Time::Clock::Clock as _;
