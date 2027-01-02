//! # Build::Coordinator::Session::Owner::Completion::On_Completed: apply one Operations settlement to the live stage

impl super::super::Struct {
	/// Apply one `Operations` settlement to the live stage. Stale completions
	/// (wrong key or wrong generation) are recorded and never applied.
	pub(in crate::Build::Coordinator::Session::Owner) fn On_Completed(
		&mut self,

		Op: RequestKey,

		Outcome: Operation_Outcome<String, String>,

		out: &mut Outbox<Event>,
	) {
		let Matches = match self.Active.as_ref() {
			Some(Active) => {
				Active.Outcome == Run_Outcome::Running
					&& Active.Generation == self.Generation
					&& Active.Current_Op == Some(Op)
			},

			None => false,
		};

		if !Matches {
			self.Stale_Completion(Op, out);

			return;
		}

		let (Index, Spec, Run, Generation, Plan_Key, Timeout, Duration_Ms) =
			match self.Active.as_ref() {
				Some(Active) => {
					let Index = Active.Current;

					let Spec = Active.Plan.Stages[Index].clone();

					let Timeout = Spec.Timeout.unwrap_or(self.Options.Timeout);

					let Duration_Ms = Active
						.Stage_Started
						.map(|Started| {
							self.Clock
								.Uptime()
								.saturating_sub(Started)
								.as_millis() as u64
						})
						.unwrap_or(0);

					(
						Index,
						Spec,
						Active.Run,
						Active.Generation,
						Active.Plan_Key.clone(),
						Timeout,
						Duration_Ms,
					)
				},

				None => {
					self.Stale_Completion(Op, out);

					return;
				},
			};

		match Outcome {
			Operation_Outcome::Completed(Detail) => {
				if let Some(Active) = self.Active.as_mut() {
					Active.Stages[Index] = Stage_State::Completed;

					Active.Details[Index] = Some(Detail.clone());

					Active.Durations[Index] = Some(Duration_Ms);

					Active.Current_Op = None;

					Active.Stage_Started = None;

					Active.Current += 1;
				}

				self.Counters.Stages_Completed += 1;

				self.Record(Record {
					Run,
					Generation,
					Plan_Key,
					Scope: Record_Scope::Stage,
					Stage: Some(Spec.Kind.clone()),
					Index: Some(Index),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Completed,
					Detail: Some(Detail.clone()),
					Duration_Ms,
				});

				out.push(Event::Stage_Settled {
					Run,
					Generation,
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Completed,
					Duration_Ms,
					Detail: Some(Detail),
				});

				self.Publish();

				self.Start_Current(out);
			},

			Operation_Outcome::Failed(Why)
			| Operation_Outcome::Degraded(Why) => {
				let Skipped = self.Fail_Stage(
					Index,
					Stage_State::Failed,
					Why.clone(),
					Duration_Ms,
				);

				self.Counters.Stages_Failed += 1;

				self.Counters.Stages_Skipped += Skipped;

				self.Record(Record {
					Run,
					Generation,
					Plan_Key,
					Scope: Record_Scope::Stage,
					Stage: Some(Spec.Kind.clone()),
					Index: Some(Index),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Failed,
					Detail: Some(Why.clone()),
					Duration_Ms,
				});

				out.push(Event::Stage_Settled {
					Run,
					Generation,
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Failed,
					Duration_Ms,
					Detail: Some(Why.clone()),
				});

				self.Fail_Run(
					Run_Outcome::Failed,
					Some(Index),
					Record_Kind::Failed,
					Error_Kind::Failed,
					Why,
					out,
				);
			},

			Operation_Outcome::Cancelled => {
				let Message =
					format!("build stage `{}` was cancelled", Spec.Name);

				let Skipped = self.Fail_Stage(
					Index,
					Stage_State::Cancelled,
					Message.clone(),
					Duration_Ms,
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
					Op: Some(Op),
					Outcome: Record_Kind::Cancelled,
					Detail: Some(Message.clone()),
					Duration_Ms,
				});

				out.push(Event::Stage_Settled {
					Run,
					Generation,
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Cancelled,
					Duration_Ms,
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
			},

			Operation_Outcome::TimedOut => {
				let Message = format!(
					"build stage `{}` exceeded the {:?} deadline",
					Spec.Name, Timeout
				);

				let Skipped = self.Fail_Stage(
					Index,
					Stage_State::Timed_Out,
					Message.clone(),
					Duration_Ms,
				);

				self.Counters.Stages_Timed_Out += 1;

				self.Counters.Stages_Skipped += Skipped;

				self.Record(Record {
					Run,
					Generation,
					Plan_Key,
					Scope: Record_Scope::Stage,
					Stage: Some(Spec.Kind.clone()),
					Index: Some(Index),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Timed_Out,
					Detail: Some(Message.clone()),
					Duration_Ms,
				});

				out.push(Event::Stage_Settled {
					Run,
					Generation,
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					Op: Some(Op),
					Outcome: Record_Kind::Timed_Out,
					Duration_Ms,
					Detail: Some(Message.clone()),
				});

				self.Fail_Run(
					Run_Outcome::Timed_Out,
					Some(Index),
					Record_Kind::Timed_Out,
					Error_Kind::Timed_Out,
					Message,
					out,
				);
			},
		}
	}
}

use ::Reactor::{Actor::Outbox, Outcome as Operation_Outcome, RequestKey};

use crate::Build::Coordinator::{
    Outcome::Record::Struct as Record,
    Protocol::Event::Enum as Event,
    Vocabulary::{
        Error_Kind::Enum as Error_Kind,
        Record_Kind::Enum as Record_Kind,
        Record_Scope::Enum as Record_Scope,
        Run_Outcome::Enum as Run_Outcome,
        Stage_State::Enum as Stage_State,
    },
};

use Hosted::Time::Clock as _;
