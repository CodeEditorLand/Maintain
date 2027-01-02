//! # Build::Coordinator::Session::Owner::Command::Supersede: supersede the live run, settle waiters and cancel the live operation

impl super::super::Struct {
	/// Supersede the live run (`Invalidate` or `Shutdown`): settle its waiters,
	/// mark the running stage `Invalidated`, skip later stages and cancel the
	/// live operation. Returns whether a run was superseded.
	pub(in crate::Build::Coordinator::Session::Owner) fn Supersede(
		&mut self,

		Reason: &str,

		Kind: Record_Kind,

		Outcome: Run_Outcome,

		Error_Kind_Value: Error_Kind,

		out: &mut Outbox<Event>,
	) -> bool {
		let Some(mut Active) = self.Active.take() else {
			return false;
		};

		Active.Token.Cancel();

		let Index = Active.Current;

		let Spec = Active.Plan.Stages.get(Index).cloned();

		let Op = Active.Current_Op.take();

		let Duration_Ms = Active
			.Stage_Started
			.take()
			.map(|Started| {
				self.Clock.Uptime().saturating_sub(Started).as_millis() as u64
			})
			.unwrap_or(0);

		let mut Skipped = 0u64;

		if let Some(Spec) = &Spec {
			if Active.Stages.get(Index).copied() == Some(Stage_State::Running) {
				Active.Stages[Index] = Stage_State::Invalidated;

				Active.Details[Index] = Some(Reason.to_string());

				Active.Durations[Index] = Some(Duration_Ms);

				Skipped = Mark_Skipped(&mut Active, Index + 1);

				self.Counters.Stages_Invalidated += 1;

				self.Record(Record {
					Run: Active.Run,
					Generation: Active.Generation,
					Plan_Key: Active.Plan_Key.clone(),
					Scope: Record_Scope::Stage,
					Stage: Some(Spec.Kind.clone()),
					Index: Some(Index),
					Name: Spec.Name.clone(),
					Op,
					Outcome: Kind,
					Detail: Some(Reason.to_string()),
					Duration_Ms,
				});

				out.push(Event::Stage_Settled {
					Run: Active.Run,
					Generation: Active.Generation,
					Index,
					Kind: Spec.Kind.clone(),
					Name: Spec.Name.clone(),
					Op,
					Outcome: Kind,
					Duration_Ms,
					Detail: Some(Reason.to_string()),
				});
			}
		}

		self.Counters.Stages_Skipped += Skipped;

		Active.Outcome = Outcome;

		Active.Current_Op = None;

		Active.Stage_Started = None;

		Active.Message = Some(Reason.to_string());

		let View = Active.View(self.Clock.Uptime());

		let Total_Duration_Ms = View.Duration_Ms;

		self.Counters.Runs_Invalidated += 1;

		self.Record(Record {
			Run: Active.Run,
			Generation: Active.Generation,
			Plan_Key: Active.Plan_Key.clone(),
			Scope: Record_Scope::Run,
			Stage: Spec.as_ref().map(|Each| Each.Kind.clone()),
			Index: Spec.as_ref().map(|_| Index),
			Name: String::from("run"),
			Op: None,
			Outcome: Kind,
			Detail: Some(Reason.to_string()),
			Duration_Ms: Total_Duration_Ms,
		});

		out.push(Event::Run_Settled {
			Run: Active.Run,
			Generation: Active.Generation,
			Outcome,
			Duration_Ms: Total_Duration_Ms,
			Message: Some(Reason.to_string()),
		});

		let Error = Run_Error {
			Kind: Error_Kind_Value,

			Stage: Spec.as_ref().map(|Each| Each.Kind.clone()),

			Message: Reason.to_string(),
		};

		for Waiter in Active.Waiters.drain(..) {
			let _ = Waiter.send(Err(Error.clone()));
		}

		self.Last = Some(View);

		if let (Some(Operations), Some(Op)) = (self.Operations.clone(), Op) {
			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let _ = Operations.cancel(Op).await;
				},
			);
		}

		true
	}
}

use ::Reactor::Actor::Outbox;

use crate::Build::Coordinator::{
    Outcome::{Error::Struct as Run_Error, Record::Struct as Record},
    Protocol::Event::Enum as Event,
    Session::Mark_Skipped::Fn as Mark_Skipped,
    Vocabulary::{
        Error_Kind::Enum as Error_Kind,
        Record_Kind::Enum as Record_Kind,
        Record_Scope::Enum as Record_Scope,
        Run_Outcome::Enum as Run_Outcome,
        Stage_State::Enum as Stage_State,
    },
};

use Hosted::Time::Clock as _;
