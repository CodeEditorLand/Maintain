//! # Build::Coordinator::Handle::Cancel_All: cancel every live stage operation

impl super::Struct {
	/// Cancel every live stage operation.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Cancel_All(&self) -> Result<usize, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Cancel_All { Reply })
			.await
			.map_err(|_| String::from("build coordinator is closed"))?;

		Response
			.await
			.map_err(|_| String::from("build coordinator dropped the request"))
	}
}

use tokio::sync::oneshot;

use crate::Build::Coordinator::Protocol::Command::Enum as Command;
