//! # Build::Coordinator::Session::Owner::Command::Run: admit one run, coalesce it onto the live run, or refuse it explicitly

impl super::super::Struct {
	/// Admit one run, coalesce it onto the live run for the same plan key, or
	/// refuse it explicitly (busy, closed, writing stage in check mode).
	pub(in crate::Build::Coordinator::Session::Owner) fn Run(
		&mut self,

		Plan: Arc<Plan>,

		Key: String,

		Mode: Run_Mode,

		Reply: oneshot::Sender<Result<Report, Run_Error>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			self.Counters.Rejected += 1;

			out.push(Event::Rejected {
				Plan_Key: Key,
				Reason: Reject_Reason::Closed,
			});

			self.Publish();

			let _ = Reply.send(Err(Run_Error::Closed()));

			return;
		}

		let Active_Info = self.Active.as_ref().map(|Active| {
			(
				Active.Run,
				Active.Plan_Key.clone(),
				Active.Generation,
				Active.Outcome,
			)
		});

		if let Some((
			Active_Run,
			Active_Key,
			Active_Generation,
			Active_Outcome,
		)) = Active_Info
		{
			if Active_Key == Key
				&& Active_Generation == self.Generation
				&& Active_Outcome == Run_Outcome::Running
			{
				if let Some(Active) = self.Active.as_mut() {
					Active.Waiters.push(Reply);
				}

				self.Counters.Coalesced += 1;

				out.push(Event::Coalesced { Run: Active_Run, Plan_Key: Key });

				self.Publish();

				return;
			}

			self.Counters.Rejected += 1;

			out.push(Event::Rejected {
				Plan_Key: Key.clone(),
				Reason: Reject_Reason::Busy,
			});

			self.Publish();

			let _ = Reply.send(Err(Run_Error {
				Kind:Error_Kind::Busy,
				Stage:None,
				Message:format!(
					"build coordinator is busy with run {Active_Run} ({Active_Key}); retry after it settles"
				),
			}));

			return;
		}

		if Mode == Run_Mode::Check {
			if let Some(Spec) = Plan.First_Writing_Stage() {
				let Message = format!(
					"build coordinator Check mode refuses writing stage `{}`",
					Spec.Name
				);

				self.Counters.Rejected += 1;

				out.push(Event::Rejected {
					Plan_Key: Key,
					Reason: Reject_Reason::Not_Read_Only,
				});

				self.Publish();

				let _ = Reply.send(Err(Run_Error {
					Kind: Error_Kind::Not_Read_Only,
					Stage: Some(Spec.Kind.clone()),
					Message,
				}));

				return;
			}
		}

		self.Next_Run += 1;

		let Run = self.Next_Run;

		let Count = Plan.Stages.len();

		self.Active = Some(Run_State {
			Run,
			Generation: self.Generation,
			Plan_Key: Key.clone(),
			Plan: Arc::clone(&Plan),
			Mode,
			Token: Cancel_Token::New(),
			Stages: vec![Stage_State::Pending; Count],
			Ops: vec![None; Count],
			Details: vec![None; Count],
			Durations: vec![None; Count],
			Current: 0,
			Current_Op: None,
			Stage_Started: None,
			Started: self.Clock.Uptime(),
			Outcome: Run_Outcome::Running,
			Message: None,
			Waiters: vec![Reply],
		});

		self.Counters.Runs_Submitted += 1;

		out.push(Event::Run_Started {
			Run,
			Generation: self.Generation,
			Plan_Key: Key,
			Stages: {
				let Eliminated: Vec<Stage_Kind> =
					Plan.Stages.iter().map(|Each| Each.Kind.clone()).collect();

				Eliminated
			},
		});

		self.Publish();

		self.Start_Current(out);
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox;
use tokio::sync::oneshot;

use crate::Build::Coordinator::{
    Outcome::{Error::Struct as Run_Error, Report::Struct as Report},
    Plan::{Cancel_Token::Struct as Cancel_Token, Struct as Plan},
    Protocol::Event::Enum as Event,
    Session::Run_State::Struct as Run_State,
    Vocabulary::{
        Error_Kind::Enum as Error_Kind,
        Reject_Reason::Enum as Reject_Reason,
        Run_Mode::Enum as Run_Mode,
        Run_Outcome::Enum as Run_Outcome,
        Stage_Kind::Enum as Stage_Kind,
        Stage_State::Enum as Stage_State,
    },
};
