//! # Build::Coordinator::Handle::Run_Checked: run one read-only check plan through the session

impl super::Struct {
	/// Run one read-only check plan through the session.
	///
	/// # Errors
	///
	/// Returns `Run_Error::Not_Read_Only` before admission when the plan names
	/// a writing stage, plus every refusal `Run` can return.
	pub async fn Run_Checked(&self, Plan: &Plan) -> Result<Report, Run_Error> {
		self.Run_In_Mode(Run_Mode::Check, Plan).await
	}
}

use crate::Build::Coordinator::{
    Outcome::{Error::Struct as Run_Error, Report::Struct as Report},
    Plan::Struct as Plan,
    Vocabulary::Run_Mode::Enum as Run_Mode,
};
