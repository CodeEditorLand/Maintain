//! # Knowledge::Round::Outcome::ImplDisplay: render the outcome as one line

use std::fmt;

impl fmt::Display for super::Struct {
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
