//! # Build::Coordinator::Vocabulary::Stage_State::Is_Terminal: whether the stage reached a final state

impl super::Enum {
	/// Whether the stage reached a final state.
	pub fn Is_Terminal(self) -> bool {
		!matches!(self, Stage_State::Pending | Stage_State::Running)
	}
}

use super::Enum as Stage_State;
