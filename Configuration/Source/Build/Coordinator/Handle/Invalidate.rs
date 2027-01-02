//! # Build::Coordinator::Handle::Invalidate: supersede the live run and return the new session generation

impl super::Struct {
	/// Supersede the live run and return the new session generation.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Invalidate(&self) -> Result<u64, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Invalidate { Reply })
			.await
			.map_err(|_| String::from("build coordinator is closed"))?;

		Response
			.await
			.map_err(|_| String::from("build coordinator dropped the request"))
	}
}

use tokio::sync::oneshot;

use crate::Build::Coordinator::Protocol::Command::Enum as Command;
