//! # Knowledge::Dispatch::Fn: run the waiting producers until the claims settle

/// Run the waiting producers until the claims settle or `Cap` rounds pass.
///
/// # Errors
///
/// Returns a message when the store is absent, the Land root cannot be
/// resolved, a producer has no declared command, a command cannot start, or a
/// producer exits non-zero.
pub fn Fn(Store:&Path, Cap:u32) -> Result<super::Outcome::Struct, String> {

	if !Store.is_file() {
		return Err(format!(
			"dispatch: store {} does not exist",

			Store.display()
		));
	}

	let Root = crate::Runtime::Root::Fn::Fn().map_err(|Error| {
		format!("dispatch: Land root unresolved: {Error:?}")
	})?;

	let mut Ran:Vec<String> = Vec::new();

	let mut Rounds = 0u32;

	let mut Waiting:Vec<String> = Vec::new();

	loop {
		Rounds += 1;

		let Claims = crate::Knowledge::Claim::All::Fn(Store)?;

		let mut Needed:Vec<String> = Vec::new();

		Waiting.clear();

		for Each in &Claims {
			if Store::Runtime::Poll::Fn(
				Store,

				&[Store::Runtime::Poll::Need::Struct {
					From:&Each.From,

					Kind:&Each.Kind,

					Variant:&Each.Variant,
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

			let mut Child = std::process::Command::new(
				crate::Runtime::Shell::Resolve::Program::Fn(),
			);

			Child.arg("-c").arg(Command).current_dir(&Root);

			if crate::Runtime::Shell::Resolve::Present::Fn() {
				Child.env(
					"PATH",

					crate::Runtime::Shell::Environment::Path::Fn(&[]),
				);
			}

			let Status = Child.status().map_err(|Error| {
				format!(
					"dispatch: running `{Command}` for `{Producer}` failed to \
					 start: {Error}"
				)
			})?;

			if !Status.success() {
				return Err(format!(
					"dispatch: `{Producer}` build (`{Command}`) exited {}",

					Status
				));
			}

			Ran.push(format!("{Producer}: {Command}"));
		}
	}

	let Row = Store::Flow::Round::Advance::Fn(Store)?;

	Ok(super::Outcome::Struct {
		Ran,
		Round:Row.Round,
		Rounds,
		Settled:Row.Settled,
		Waiting,
	})
}

use std::path::Path;
