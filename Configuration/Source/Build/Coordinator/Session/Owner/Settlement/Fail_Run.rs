//! # Build::Coordinator::Session::Owner::Settlement::Fail_Run: settle the active run in a non-completed outcome and reply to every waiter

impl super::super::Struct {
	/// Settle the active run in a non-completed outcome, record its ledger row
	/// and event, reply to every waiter and keep the final view in `Last`.
	pub(in crate::Build::Coordinator::Session::Owner) fn Fail_Run(
		&mut self,

		Outcome: Run_Outcome,

		Failed_Stage: Option<usize>,

		Kind: Record_Kind,

		Error_Kind_Value: Error_Kind,

		Message: String,

		out: &mut Outbox<Event>,
	) {
		let Some(mut Active) = self.Active.take() else {
			return;
		};

		Active.Outcome = Outcome;

		Active.Current_Op = None;

		Active.Stage_Started = None;

		Active.Message = Some(Message.clone());

		let View = Active.View(self.Clock.Uptime());

		let Duration_Ms = View.Duration_Ms;

		match Outcome {
			Run_Outcome::Failed => self.Counters.Runs_Failed += 1,

			Run_Outcome::Cancelled => self.Counters.Runs_Cancelled += 1,

			Run_Outcome::Timed_Out => self.Counters.Runs_Timed_Out += 1,

			Run_Outcome::Invalidated => self.Counters.Runs_Invalidated += 1,

			_ => {},
		}

		let Stage = Failed_Stage
			.and_then(|Index| Active.Plan.Stages.get(Index))
			.map(|Each| Each.Kind.clone());

		self.Record(Record {
			Run: Active.Run,
			Generation: Active.Generation,
			Plan_Key: Active.Plan_Key.clone(),
			Scope: Record_Scope::Run,
			Stage: Stage.clone(),
			Index: Failed_Stage,
			Name: String::from("run"),
			Op: None,
			Outcome: Kind,
			Detail: Some(Message.clone()),
			Duration_Ms,
		});

		out.push(Event::Run_Settled {
			Run: Active.Run,
			Generation: Active.Generation,
			Outcome,
			Duration_Ms,
			Message: Some(Message.clone()),
		});

		let Error = Run_Error { Kind: Error_Kind_Value, Stage, Message };

		for Waiter in Active.Waiters.drain(..) {
			let _ = Waiter.send(Err(Error.clone()));
		}

		self.Last = Some(View);

		self.Publish();
	}
}

use ::Reactor::Actor::Outbox;

use crate::Build::Coordinator::{
    Outcome::{Error::Struct as Run_Error, Record::Struct as Record},
    Protocol::Event::Enum as Event,
    Vocabulary::{
        Error_Kind::Enum as Error_Kind,
        Record_Kind::Enum as Record_Kind,
        Record_Scope::Enum as Record_Scope,
        Run_Outcome::Enum as Run_Outcome,
    },
};

use Hosted::Time::Clock as _;
