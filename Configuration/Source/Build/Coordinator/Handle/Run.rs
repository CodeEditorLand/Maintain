//! # Build::Coordinator::Handle::Run: run one plan in Run_Mode::Build through the session

impl super::Struct {
	/// Run one plan in `Run_Mode::Build` through the session.
	///
	/// # Errors
	///
	/// Returns `Run_Error` for a stage failure, cancellation, deadline,
	/// invalidation, busy/closed rejection or a closed channel.
	pub async fn Run(&self, Plan: &Plan) -> Result<Report, Run_Error> {
		self.Run_In_Mode(Run_Mode::Build, Plan).await
	}
}

use crate::Build::Coordinator::{
    Outcome::{Error::Struct as Run_Error, Report::Struct as Report},
    Plan::Struct as Plan,
    Vocabulary::Run_Mode::Enum as Run_Mode,
};
