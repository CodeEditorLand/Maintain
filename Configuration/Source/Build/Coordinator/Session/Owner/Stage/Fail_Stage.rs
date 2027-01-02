//! # Build::Coordinator::Session::Owner::Stage::Fail_Stage: mark the current stage terminal, skip later pending stages and return the skipped count

impl super::super::Struct {
	/// Mark the current stage in a non-completed terminal state, skip every
	/// later pending stage and return the skipped count.
	pub(in crate::Build::Coordinator::Session::Owner) fn Fail_Stage(
		&mut self,

		Index: usize,

		State: Stage_State,

		Detail: String,

		Duration_Ms: u64,
	) -> u64 {
		match self.Active.as_mut() {
			Some(Active) => {
				Active.Stages[Index] = State;

				Active.Details[Index] = Some(Detail);

				Active.Durations[Index] = Some(Duration_Ms);

				Active.Current_Op = None;

				Active.Stage_Started = None;

				Mark_Skipped(Active, Index + 1)
			},

			None => 0,
		}
	}
}

use crate::Build::Coordinator::{
    Session::Mark_Skipped::Fn as Mark_Skipped,
    Vocabulary::Stage_State::Enum as Stage_State,
};
