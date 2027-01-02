//! # Build::Coordinator::Handle::Subscribe: observe every newly published snapshot

impl super::Struct {
	/// Observe every newly published snapshot (progress, counters, ledger).
	///
	/// `Latest` coalesces intermediate values for a slow receiver; use the
	/// `Sink` passed to `Start` for every transition event.
	pub fn Subscribe(&self) -> tokio::sync::watch::Receiver<Arc<Snapshot>> {
		self.Inner.View.subscribe()
	}
}

use std::sync::Arc;

use crate::Build::Coordinator::View::Snapshot::Struct as Snapshot;
