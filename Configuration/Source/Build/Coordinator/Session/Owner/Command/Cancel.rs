//! # Build::Coordinator::Session::Owner::Command::Cancel: cancel one live stage operation by its generational key

impl super::super::Struct {
	/// Cancel one live stage operation by its generational key and flip the
	/// run's cooperative token when the key belongs to the active run.
	pub(in crate::Build::Coordinator::Session::Owner) fn Cancel(
		&mut self,

		Op: RequestKey,

		Reply: oneshot::Sender<bool>,
	) {
		if let Some(Active) = self.Active.as_ref() {
			if Active.Current_Op == Some(Op) {
				Active.Token.Cancel();
			}
		}

		let Some(Operations) = self.Operations.clone() else {
			let _ = Reply.send(false);

			return;
		};

		if Hosted::Execution::Runtime::Available() {
			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let Won = Operations.cancel(Op).await;

					let _ = Reply.send(Won);
				},
			);
		} else {
			let _ = Reply.send(false);
		}
	}
}

use ::Reactor::RequestKey;
use tokio::sync::oneshot;
