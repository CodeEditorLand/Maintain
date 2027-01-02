//! # Build::Coordinator::Session::Owner::Settlement::Complete_Run: settle the active run as completed and reply with its typed report

impl super::super::Struct {
	/// Settle the active run as completed and reply with its typed report.
	pub(in crate::Build::Coordinator::Session::Owner) fn Complete_Run(&mut self, out: &mut Outbox<Event>) {
		let Some(mut Active) = self.Active.take() else {
			return;
		};

		Active.Outcome = Run_Outcome::Completed;

		Active.Current_Op = None;

		Active.Stage_Started = None;

		let View = Active.View(self.Clock.Uptime());

		let Duration_Ms = View.Duration_Ms;

		self.Counters.Runs_Completed += 1;

		self.Record(Record {
			Run: Active.Run,
			Generation: Active.Generation,
			Plan_Key: Active.Plan_Key.clone(),
			Scope: Record_Scope::Run,
			Stage: None,
			Index: None,
			Name: String::from("run"),
			Op: None,
			Outcome: Record_Kind::Completed,
			Detail: None,
			Duration_Ms,
		});

		out.push(Event::Run_Settled {
			Run: Active.Run,
			Generation: Active.Generation,
			Outcome: Run_Outcome::Completed,
			Duration_Ms,
			Message: None,
		});

		let Report = Report {
			Run: Active.Run,

			Generation: Active.Generation,

			Plan_Key: Active.Plan_Key.clone(),

			Outcome: Run_Outcome::Completed,

			Stages: View.Stages.clone(),

			Duration_Ms,
		};

		for Waiter in Active.Waiters.drain(..) {
			let _ = Waiter.send(Ok(Report.clone()));
		}

		self.Last = Some(View);

		self.Publish();
	}
}

use ::Reactor::Actor::Outbox;

use crate::Build::Coordinator::{
    Outcome::{Record::Struct as Record, Report::Struct as Report},
    Protocol::Event::Enum as Event,
    Vocabulary::{
        Record_Kind::Enum as Record_Kind,
        Record_Scope::Enum as Record_Scope,
        Run_Outcome::Enum as Run_Outcome,
    },
};

use Hosted::Time::Clock as _;
