//! # Build::Coordinator::Handle::Snapshot: the newest published session snapshot

impl super::Struct {
	/// The newest published session snapshot (lock-free, never awaits).
	pub fn Snapshot(&self) -> Snapshot {
		let View = self.Inner.View.borrow();

		(**View).clone()
	}
}

use crate::Build::Coordinator::View::Snapshot::Struct as Snapshot;
