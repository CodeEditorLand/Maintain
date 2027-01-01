//! # Knowledge::Round::Outcome::ImplDisplay: render the outcome as one line

impl fmt::Display for super::RoundOutcomeRow {

	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		let How = match (self.Converged, self.Oscillated) {
			(true, _) => "converged",

			(_, true) => "oscillated",

			_ => "unsettled",
		};

		write!(
			Form,

			"{How} after {} round(s), state {}",

			self.Rounds, self.State
		)
	}
}

use std::fmt;
