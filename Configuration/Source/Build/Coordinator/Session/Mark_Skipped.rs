//! # Build::Coordinator::Session::Mark_Skipped: mark later pending stages skipped and count them

/// Mark every still-pending stage from `From` onward `Skipped` and return how
/// many were marked.
pub(in crate::Build::Coordinator::Session) fn Fn(
	Active: &mut Run_State,

	From: usize,
) -> u64 {
	let mut Count = 0u64;

	for Index in From..Active.Stages.len() {
		if Active.Stages[Index] == Stage_State::Pending {
			Active.Stages[Index] = Stage_State::Skipped;

			Count += 1;
		}
	}

	Count
}

use crate::Build::Coordinator::{
	Session::Run_State::Struct as Run_State,
	Vocabulary::Stage_State::Enum as Stage_State,
};
