//! # Knowledge::Dispatch: run the producers the round says are needed
//!
//! ## Contract
//!
//! - `Fn(Store, Cap) -> Result<Outcome, String>`: reads every claim, evaluates
//!   readiness through `Store::Poll::Fn`, groups waiting claims by producer,
//!   runs each declared producer command from the Land root, and repeats until
//!   no producer is needed or `Rounds > Cap`.
//! - `Outcome` records evaluation rounds, producers run, still-waiting claims,
//!   and the round row from `Store::Round::Advance::Fn`.
//! - `MUST` run only producers in `Producers` and refuse an undeclared producer
//!   by name (mechanism: `Result`).
//! - Refuses an absent store (mechanism: `Result`), a failed producer start or
//!   non-zero exit (mechanism: `Result`), and an unresolved Land root
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not retry a producer after a failed command; the first failure
//!   returns.
//! - Does not verify published artefacts beyond `Store::Poll` readiness.
//! - A producer command runs through `sh -c` (the resolved POSIX shell, with
//!   its directory on the child `PATH`); shell interpretation is part of the
//!   declared command.
//!
//! Cohesive mechanism: `Outcome` is the result of `Fn`; `Producers` and
//! `Command_For` are its declaration table and lookup.

use std::path::Path;

/// Each producer's build command, run from the Land root.
const Producers:&[(&str, &str)] = &[
	("Rest", "sh Element/Rest/prepublishOnly.sh"),

	("Wind", "sh Element/Wind/Source/prepublishOnly.sh"),

	("Worker", "sh Element/Worker/Source/prepublishOnly.sh"),

	("Common", "pnpm --dir Element/Common run prepublishOnly"),

	("Sky", "pnpm --dir Element/Sky run prepublishOnly"),

	("Mountain", "cargo build -p Mountain"),
];

/// The declared command for `Element`, when one is declared.
fn Command_For(Element:&str) -> Option<&'static str> {

	Producers
		.iter()
		.find(|(Known, _)| *Known == Element)
		.map(|(_, Command)| *Command)
}

/// What one dispatch run did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {

	/// Evaluation rounds performed.
	pub Rounds:u32,

	/// Producers whose build command ran, in order.
	pub Ran:Vec<String>,

	/// Claims still waiting when the run stopped.
	pub Waiting:Vec<String>,

	/// The round row written after the run (`Store::Round::Advance::Fn`).
	pub Round:u64,

	/// Whether that round found the state unchanged.
	pub Settled:bool,
}

/// Run the waiting producers until the claims settle or `Cap` rounds pass.
///
/// # Errors
///
/// Returns a message when the store is absent, the Land root cannot be
/// resolved, a producer has no declared command, a command cannot start, or a
/// producer exits non-zero.
pub fn Fn(Store:&Path, Cap:u32) -> Result<Outcome, String> {

	if !Store.is_file() {
		return Err(format!(
			"dispatch: store {} does not exist",

			Store.display()
		));
	}

	let Root = crate::Runtime::Root::Fn().map_err(|Error| {
		format!("dispatch: Land root unresolved: {Error:?}")
	})?;

	let mut Ran:Vec<String> = Vec::new();

	let mut Rounds = 0u32;

	let mut Waiting:Vec<String> = Vec::new();

	loop {
		Rounds += 1;

		let Claims = crate::Knowledge::Claim::All(Store)?;

		let mut Needed:Vec<String> = Vec::new();

		Waiting.clear();

		for Each in &Claims {
			if Store::Poll::Fn(
				Store,

				&[Store::Poll::Need {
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
			let Command = Command_For(Producer).ok_or_else(|| {
				format!(
					"dispatch: no build command is declared for producer \
					 `{Producer}`"
				)
			})?;

			let mut Child =
				std::process::Command::new(crate::Runtime::Shell::Program());

			Child.arg("-c").arg(Command).current_dir(&Root);

			if crate::Runtime::Shell::Present() {
				Child.env("PATH", crate::Runtime::Shell::Path(&[]));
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

	let Row = Store::Round::Advance::Fn(Store)?;

	Ok(Outcome { Ran, Round:Row.Round, Rounds, Settled:Row.Settled, Waiting })
}
