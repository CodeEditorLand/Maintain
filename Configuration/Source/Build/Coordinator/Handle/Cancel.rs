//! # Build::Coordinator::Handle::Cancel: cancel one live stage operation by its generational key

impl super::Struct {
	/// Cancel one live stage operation by its generational key.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Cancel(&self, Op: RequestKey) -> Result<bool, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Cancel { Op, Reply })
			.await
			.map_err(|_| String::from("build coordinator is closed"))?;

		Response
			.await
			.map_err(|_| String::from("build coordinator dropped the request"))
	}
}

use ::Reactor::RequestKey;
use tokio::sync::oneshot;

use crate::Build::Coordinator::Protocol::Command::Enum as Command;
