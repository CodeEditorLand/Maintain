//! # Build::Coordinator::Session::Run_State::View: project the owned state into an immutable view

impl super::Struct {
	/// Project the owned state into an immutable view.
	pub(in crate::Build::Coordinator::Session) fn View(
		&self,

		Now: Duration,
	) -> Run_View {
		let Stages: Vec<Stage_View> = self
			.Plan
			.Stages
			.iter()
			.enumerate()
			.map(|(Index, Spec)| {
				Stage_View {
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					State: self.Stages[Index],
					Op: self.Ops[Index],
					Detail: self.Details[Index].clone(),
					Duration_Ms: self.Durations[Index],
				}
			})
			.collect();

		Run_View {
			Run: self.Run,

			Generation: self.Generation,

			Plan_Key: self.Plan_Key.clone(),

			Outcome: self.Outcome,

			Current: match self.Outcome {
				Run_Outcome::Running => Some(self.Current),

				_ => None,
			},

			Stages,

			Waiters: self.Waiters.len(),

			Duration_Ms: Now.saturating_sub(self.Started).as_millis() as u64,

			Message: self.Message.clone(),
		}
	}
}

use std::time::Duration;

use crate::Build::Coordinator::{
	View::{Run_View::Struct as Run_View, Stage_View::Struct as Stage_View},
	Vocabulary::Run_Outcome::Enum as Run_Outcome,
};
