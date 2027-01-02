//! # Build::Coordinator::Handle::Inner::ImplDrop: drop the last handle with a best-effort shutdown

impl Drop for super::Struct {
	fn drop(&mut self) {
		if self.Actor.is_closed() {
			return;
		}

		let Actor = self.Actor.clone();

		if Hosted::Execution::Runtime::Available() {
			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let _ = Actor.send(Command::Shutdown).await;
				},
			);
		} else {
			let _ = self.Actor.try_send(Command::Shutdown);
		}
	}
}

use crate::Build::Coordinator::Protocol::Command::Enum as Command;
