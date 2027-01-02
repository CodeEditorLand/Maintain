//! # Build::Coordinator::Session::Owner::Stage::Start_Current: start the current stage of the active run or finish the run when every stage completed

impl super::super::Struct {
	/// Start the current stage of the active run, or finish the run when every
	/// stage completed.
	pub(in crate::Build::Coordinator::Session::Owner) fn Start_Current(&mut self, out: &mut Outbox<Event>) {
		let Progress = match self.Active.as_ref() {
			Some(Active) if Active.Outcome == Run_Outcome::Running => {
				Some((Active.Current, Active.Plan.Stages.len()))
			},

			_ => None,
		};

		let Some((Index, Total)) = Progress else {
			return;
		};

		if Index >= Total {
			self.Complete_Run(out);

			return;
		}

		let (Spec, Run, Generation, Plan_Key, Mode, Plan, Token) =
			match self.Active.as_ref() {
				Some(Active) => {
					(
						Active.Plan.Stages[Index].clone(),
						Active.Run,
						Active.Generation,
						Active.Plan_Key.clone(),
						Active.Mode,
						Arc::clone(&Active.Plan),
						Active.Token.clone(),
					)
				},

				None => return,
			};

		if Token.Is_Cancelled() {
			let Message = format!("build stage `{}` was cancelled", Spec.Name);

			let Skipped = self.Fail_Stage(
				Index,
				Stage_State::Cancelled,
				Message.clone(),
				0,
			);

			self.Counters.Stages_Cancelled += 1;

			self.Counters.Stages_Skipped += Skipped;

			self.Record(Record {
				Run,
				Generation,
				Plan_Key,
				Scope: Record_Scope::Stage,
				Stage: Some(Spec.Kind.clone()),
				Index: Some(Index),
				Name: Spec.Name.clone(),
				Op: None,
				Outcome: Record_Kind::Cancelled,
				Detail: Some(Message.clone()),
				Duration_Ms: 0,
			});

			out.push(Event::Stage_Settled {
				Run,
				Generation,
				Index,
				Kind: Spec.Kind.clone(),
				Name: Spec.Name.clone(),
				Op: None,
				Outcome: Record_Kind::Cancelled,
				Duration_Ms: 0,
				Detail: Some(Message.clone()),
			});

			self.Fail_Run(
				Run_Outcome::Cancelled,
				Some(Index),
				Record_Kind::Cancelled,
				Error_Kind::Cancelled,
				Message,
				out,
			);

			return;
		}

		let Some(Operations) = self.Operations.clone() else {
			let Message = String::from("build coordinator is shut down");

			let Skipped =
				self.Fail_Stage(Index, Stage_State::Failed, Message.clone(), 0);

			self.Counters.Rejected += 1;

			self.Counters.Stages_Failed += 1;

			self.Counters.Stages_Skipped += Skipped;

			out.push(Event::Rejected {
				Plan_Key,
				Reason: Reject_Reason::Closed,
			});

			self.Fail_Run(
				Run_Outcome::Failed,
				Some(Index),
				Record_Kind::Failed,
				Error_Kind::Closed,
				Message,
				out,
			);

			return;
		};

		let Task_Runner = Arc::clone(&self.Runner);

		let Invocation = Invocation {
			Run,

			Generation,

			Plan,

			Index,

			Stage: Spec.clone(),

			Mode,

			Token,
		};

		let Future = async move {
			let Task = Hosted::Execution::Spawn::Blocking(
				Hosted::Execution::Lane::ExecutionLane::Background,
				move || {
					if Invocation.Mode == Run_Mode::Check {
						let _Read_Only = ::Facts::Read_Only::Enter();

						Task_Runner(&Invocation)
					} else {
						Task_Runner(&Invocation)
					}
				},
			)
			.await;

			Task.await
				.map_err(|Why| format!("build stage worker failed: {Why}"))?
		};

		let Timeout = Spec.Timeout.unwrap_or(self.Options.Timeout);

		match Operations.try_submit_timeout(Future, Timeout) {
			Ok(Handle) => {
				let Op = Handle.key();

				// The session tracks settlement by RequestKey; detaching keeps
				// the operation running for the proactor without an armed
				// caller handle.
				Handle.detach();

				if let Some(Active) = self.Active.as_mut() {
					Active.Stages[Index] = Stage_State::Running;

					Active.Ops[Index] = Some(Op);

					Active.Current_Op = Some(Op);

					Active.Stage_Started = Some(self.Clock.Uptime());
				}

				self.Counters.Stages_Started += 1;

				out.push(Event::Stage_Started {
					Run,
					Generation,
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					Op,
				});

				self.Publish();
			},

			Err(SubmitError::Overloaded(_)) => {
				let Message = format!(
					"build coordinator is at capacity ({} in flight); retry later",
					self.Options.Max_In_Flight
				);

				let Skipped = self.Fail_Stage(
					Index,
					Stage_State::Failed,
					Message.clone(),
					0,
				);

				self.Counters.Rejected += 1;

				self.Counters.Stages_Failed += 1;

				self.Counters.Stages_Skipped += Skipped;

				out.push(Event::Rejected {
					Plan_Key,
					Reason: Reject_Reason::Capacity,
				});

				self.Fail_Run(
					Run_Outcome::Failed,
					Some(Index),
					Record_Kind::Failed,
					Error_Kind::Rejected,
					Message,
					out,
				);
			},

			Err(SubmitError::Closed(_)) => {
				let Message = String::from("build coordinator is shut down");

				let Skipped = self.Fail_Stage(
					Index,
					Stage_State::Failed,
					Message.clone(),
					0,
				);

				self.Counters.Rejected += 1;

				self.Counters.Stages_Failed += 1;

				self.Counters.Stages_Skipped += Skipped;

				out.push(Event::Rejected {
					Plan_Key,
					Reason: Reject_Reason::Closed,
				});

				self.Fail_Run(
					Run_Outcome::Failed,
					Some(Index),
					Record_Kind::Failed,
					Error_Kind::Closed,
					Message,
					out,
				);
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::{Actor::Outbox, SubmitError};

use crate::Build::Coordinator::{
    Outcome::Record::Struct as Record,
    Plan::Invocation::Struct as Invocation,
    Protocol::Event::Enum as Event,
    Vocabulary::{
        Error_Kind::Enum as Error_Kind,
        Record_Kind::Enum as Record_Kind,
        Record_Scope::Enum as Record_Scope,
        Run_Mode::Enum as Run_Mode,
        Run_Outcome::Enum as Run_Outcome,
        Stage_State::Enum as Stage_State,
    },
};

use Hosted::Time::Clock as _;
