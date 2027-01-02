//! # Build::Coordinator::Handle::Run_In_Mode: run one plan in an explicit mode through the session

impl super::Struct {
	/// Run one plan in an explicit mode through the session.
	///
	/// # Errors
	///
	/// Returns the typed `Run_Error` for every non-completed settlement or
	/// admission refusal.
	pub async fn Run_In_Mode(
		&self,

		Mode: Run_Mode,

		Plan: &Plan,
	) -> Result<Report, Run_Error> {
		let Key = Plan.Key();

		let Plan = Arc::new(Plan.clone());

		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Run { Plan, Key, Mode, Reply })
			.await
			.map_err(|_| Run_Error::Closed())?;

		Response.await.map_err(|_| Run_Error::Dropped())?
	}
}

use std::sync::Arc;

use tokio::sync::oneshot;

use crate::Build::Coordinator::{
    Outcome::{Error::Struct as Run_Error, Report::Struct as Report},
    Plan::Struct as Plan,
    Protocol::Command::Enum as Command,
    Vocabulary::Run_Mode::Enum as Run_Mode,
};
