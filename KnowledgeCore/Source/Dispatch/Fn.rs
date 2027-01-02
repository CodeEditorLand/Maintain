//! # Knowledge::Dispatch::Fn: run the waiting producers until the claims settle

/// Run the waiting producers until the claims settle or `Cap` rounds pass.
///
/// # Errors
///
/// Returns a message when the store is absent, the Land root cannot be
/// resolved, a producer has no declared command, a command cannot start, or a
/// producer exits non-zero.
pub fn Fn(
	Store: &Path,

	Cap: u32,
) -> Result<super::Outcome::DispatchOutcomeRow, String> {
	if !Store.is_file() {
		return Err(format!(
			"dispatch: store {} does not exist",
			Store.display()
		));
	}

	let Root = ::Runtime::Root::Fn::Fn().map_err(|Error| {
		format!("dispatch: Land root unresolved: {Error:?}")
	})?;

	let mut Ran: Vec<String> = Vec::new();

	let mut Rounds = 0u32;

	let mut Waiting: Vec<String> = Vec::new();

	loop {
		Rounds += 1;

		let Claims = crate::Claim::All::Fn(Store)?;

		let mut Needed: Vec<String> = Vec::new();

		Waiting.clear();

		for Each in &Claims {
			if Store::Runtime::Poll::Fn(
				Store,
				&[Store::Runtime::Poll::Need::PollNeed {
					From: &Each.From,

					Kind: &Each.Kind,

					Variant: &Each.Variant,
				}],
			)?
			.Ready
			{
				continue;
			}

			Waiting
				.push(format!("{}({}/{})", Each.Element, Each.From, Each.Kind));

			if !Needed.iter().any(|Known| Known == &Each.From) {
				Needed.push(Each.From.clone());
			}
		}

		if Needed.is_empty() || Rounds > Cap {
			break;
		}

		for Producer in &Needed {
			let Command =
				super::Command_For::Fn(Producer).ok_or_else(|| {
					format!(
						"dispatch: no build command is declared for producer \
					 `{Producer}`"
					)
				})?;

			let mut Extra: Vec<(String, String)> = Vec::new();

			if ::Runtime::Shell::Resolve::Present::Fn() {
				Extra.push((
					String::from("PATH"),
					::Runtime::Shell::Environment::Path::Fn(&[]),
				));
			}

			let Specification = Hosted::Process::Specification::Specification::New(
				::Runtime::Shell::Resolve::Program::Fn(),
			)
			.With_Arguments(["-c", Command])
			.With_WorkingDirectory(Root.clone())
			.With_Environment(Extra)
			.With_Stdin(Hosted::Process::Stdin::Stdin::Inherit)
			.With_Stdout(Hosted::Process::Output::Output::Inherit)
			.With_Stderr(Hosted::Process::Output::Output::Inherit);

			let Cancel = Hosted::Process::Cancellation::New();

			let Outcome = Hosted::Process::Run::Block(&Specification, &Cancel)
				.map_err(|Error| {
					format!(
						"dispatch: running `{Command}` for `{Producer}` failed to \
						 start: {Error}"
					)
				})?;

			if !Outcome.Success {
				return Err(format!(
					"dispatch: `{Producer}` build (`{Command}`) exited {}",
					match Outcome.ExitCode {
						Some(Code) => Code.to_string(),

						None => String::from("by signal"),
					}
				));
			}

			Ran.push(format!("{Producer}: {Command}"));
		}
	}

	let Row = Store::Flow::Round::Advance::Fn(Store)?;

	Ok(super::Outcome::DispatchOutcomeRow {
		Ran,
		Round: Row.Round,
		Rounds,
		Settled: Row.Settled,
		Waiting,
	})
}

use std::path::Path;
