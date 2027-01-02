//! # Build::Coordinator::Session::Owner::Command::Cancel_All: cancel every live stage operation and flip the active run token

impl super::super::Struct {
	/// Cancel every live stage operation and flip the active run's token.
	pub(in crate::Build::Coordinator::Session::Owner) fn Cancel_All(
		&mut self,

		Reply: oneshot::Sender<usize>,
	) {
		if let Some(Active) = self.Active.as_ref() {
			Active.Token.Cancel();
		}

		let Some(Operations) = self.Operations.clone() else {
			let _ = Reply.send(0);

			return;
		};

		if Hosted::Execution::Runtime::Available() {
			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let Count = Operations.cancel_all().await;

					let _ = Reply.send(Count);
				},
			);
		} else {
			let _ = Reply.send(0);
		}
	}
}

use tokio::sync::oneshot;
