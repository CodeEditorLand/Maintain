//! # Build::Coordinator::Wiring::Run_Export: run the real export hook plan through a fresh coordinator session

/// Run the real export hook plan through a fresh coordinator session, folding
/// every hook through `Store::Workflow::Procedure::Advance` exactly like
/// `Build::Driver::Procedure::Run`.
///
/// Returns `None` when already inside a Tokio runtime or when the
/// current-thread runtime cannot be built, so the caller falls back to the
/// synchronous fold.
pub fn Fn(
	Plan: &[Store::Workflow::Step::Type],

	Context:&crate::Build::Driver::Export::Contract::Context::ContractContextRowType,
) -> Option<(Vec<Store::Workflow::Step::Type>, Result<(), String>)> {
	if Hosted::Execution::Runtime::Available() {
		return None;
	}

	let Runtime = match Hosted::Execution::Runtime::Current_Thread() {
		Ok(Runtime) => Runtime,

		Err(_) => return None,
	};

	// Stage_Spec.Name is the procedure step id; Stage_Kind maps the step's
	// export hook through From_Hook (hook names owned by
	// Export_Handlers::Const).
	let Specs: Vec<Stage_Spec> = Plan
		.iter()
		.map(|Step| {
			let Hook = Step.ID.rsplit('/').next().unwrap_or("");

			let Kind = Stage_Kind::From_Hook(Hook)
				.unwrap_or_else(|| Stage_Kind::Named(Hook.to_string()));

			Stage_Spec::New(Kind, Step.ID.clone())
		})
		.collect();

	let Coordinated_Plan = Plan::New(Specs);

	let Shared_Context = Arc::new(Context.clone());

	let Results: Arc<Mutex<Vec<Option<Result<Procedure_Outcome, String>>>>> =
		Arc::new(Mutex::new((0..Plan.len()).map(|_| None).collect::<Vec<_>>()));

	let Runner_Results = Arc::clone(&Results);

	let Runner_Context = Arc::clone(&Shared_Context);

	let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
		let Hook =
			Invocation.Stage.Name.rsplit('/').next().unwrap_or("").to_string();

		// Resolve the hook against the existing export handler table; an
		// unknown hook is the same refusal `Procedure::Run` returns.
		let Answer: Result<Procedure_Outcome, String> =
			match crate::Build::Driver::Export::Pipeline::Handler_For::Fn(&Hook)
			{
				Some(Handler) => Handler(&Runner_Context),

				None => Err(format!("unknown export hook: {Hook}")),
			};

		let Detail = match &Answer {
			Ok(One) => Ok(One.Command.clone()),

			Err(Cause) => Err(Cause.clone()),
		};

		// Store the hook outcome by stage index. `Advance` runs in the caller
		// after the session settles, so a late worker can never mutate the
		// folded `Steps` the caller reads.
		if let Some(Slot) = Runner_Results
			.lock()
			.unwrap_or_else(|Each| Each.into_inner())
			.get_mut(Invocation.Index)
		{
			*Slot = Some(Answer);
		}

		Detail
	});

	let (Outcome, Last) =
		Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async move {
			let Handle = Start(Options::default(), Runner, |_| {});

			let Outcome = Handle.Run(&Coordinated_Plan).await;

			let Last = Handle.Snapshot().Last;

			(Outcome, Last)
		});

	// Fold only the stages the session reports as settled (`Completed` or
	// `Failed`); a timed-out, cancelled or invalidated stage is never read
	// from the shared slot, so its still-running worker cannot affect the
	// returned steps.
	let mut Steps = Plan.to_vec();

	let mut Results = Results.lock().unwrap_or_else(|Each| Each.into_inner());

	let Stages = Last.map(|View| View.Stages).unwrap_or_default();

	let mut Failure: Option<String> = None;

	for Index in 0..Plan.len() {
		let Hook = Plan[Index].ID.rsplit('/').next().unwrap_or("").to_string();

		let State = Stages.get(Index).map(|Each| Each.State);

		match State {
			Some(Stage_State::Completed) => {
				match Results[Index].take() {
					Some(Ok(One)) => {
						match Store::Workflow::Procedure::Advance::Fn(
							Steps.as_slice(),
							&Hook,
							"Ran",
							&One.Digest,
							&One.Command,
							&One.Gate,
							&One.Receipt,
						) {
							Ok(Next) => Steps = Next,

							Err(Cause) => {
								Failure = Some(Cause);

								break;
							},
						}
					},

					Some(Err(Cause)) => {
						match Store::Workflow::Procedure::Advance::Fn(
							Steps.as_slice(),
							&Hook,
							"Refused",
							"",
							"",
							"",
							"",
						) {
							Ok(Next) => Steps = Next,

							Err(Advance_Cause) => {
								Failure = Some(Advance_Cause);

								break;
							},
						}

						Failure = Some(Cause);

						break;
					},

					None => {
						Failure = Some(format!(
							"build stage `{}` completed without a recorded hook outcome",
							Plan[Index].ID
						));

						break;
					},
				}
			},

			Some(Stage_State::Failed) => {
				let Recorded = Results[Index].take();

				if let Some(Err(Cause)) = Recorded {
					match Store::Workflow::Procedure::Advance::Fn(
						Steps.as_slice(),
						&Hook,
						"Refused",
						"",
						"",
						"",
						"",
					) {
						Ok(Next) => Steps = Next,

						Err(Advance_Cause) => {
							Failure = Some(Advance_Cause);

							break;
						},
					}

					Failure = Some(Cause);

					break;
				}

				Failure = Some(
					Outcome
						.as_ref()
						.err()
						.map(|Why| Why.Message.clone())
						.unwrap_or_else(|| {
							format!("build stage `{}` failed", Plan[Index].ID)
						}),
				);

				break;
			},

			_ => {
				Failure = Some(
					Outcome
						.as_ref()
						.err()
						.map(|Why| Why.Message.clone())
						.unwrap_or_else(|| {
							String::from("export run did not complete")
						}),
				);

				break;
			},
		}
	}

	drop(Results);

	let Result = match Failure {
		Some(Cause) => Err(Cause),

		None => {
			match Outcome {
				Ok(_) => Ok(()),

				Err(Why) => Err(Why.Message),
			}
		},
	};

	Some((Steps, Result))
}

use std::sync::{Arc, Mutex};

use crate::Build::{
    Coordinator::{
        Entry::Start::Fn as Start,
        Plan::{
            Invocation::Struct as Invocation,
            Runner::Type as Runner,
            Stage_Spec::Struct as Stage_Spec,
            Struct as Plan,
        },
        View::Options::Struct as Options,
        Vocabulary::{
            Stage_Kind::Enum as Stage_Kind,
            Stage_State::Enum as Stage_State,
        },
    },
    Driver::Procedure::Outcome::ProcedureOutcomeRow as Procedure_Outcome,
};
