//! # Knowledge::Dispatch: run the producers the round says are needed
//!
//! ## What this is
//!
//! The runner the fixed-point loop was missing: `Fn` reads every claim,
//! asks `Store::Poll` which ones are not ready, groups the waiting ones by
//! their producer Element, and runs each producer's build command (the
//! declared table `Producers`) from the Land root. It then re-evaluates
//! readiness and repeats until every claim is ready, no producer is needed,
//! or the round cap is reached.
//!
//! ## Why it exists
//!
//! The round could say who was ready; it could not run them. An Element's
//! build is a separate process, so the dispatcher starts that process with
//! the Element's own declared command and lets the build publish its own
//! artefact; the next evaluation reads the published record, never a guess.
//!
//! ## What it refuses
//!
//! - A producer with no declared command: refused by name, never skipped.
//! - A producer whose build exits non-zero: the dispatcher stops and reports
//!   the producer and exit status, never claiming the round progressed.
//! - An absent store: reported, never read as "no claims".

use std::path::Path;

/// Each producer's build command, run from the Land root.
const Producers:&[(&str, &str)] = &[
	("Rest", "bash Element/Rest/prepublishOnly.sh"),
	("Wind", "bash Element/Wind/Source/prepublishOnly.sh"),
	("Cocoon", "sh Element/Cocoon/Source/prepublishOnly.sh"),
	("Worker", "bash Element/Worker/Source/prepublishOnly.sh"),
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

	/// The round row written after the run (`Store::Round::Advance`).
	pub Round:u64,

	/// Whether that round found the state unchanged.
	pub Settled:bool,
}

/// Run the waiting producers until the claims settle or `Cap` rounds pass.
pub fn Fn(Store:&Path, Cap:u32) -> Result<Outcome, String> {
	if !Store.is_file() {
		return Err(format!(
			"dispatch: store {} does not exist",
			Store.display()
		));
	}

	let Root = crate::Runtime::Root::Fn()
		.map_err(|Error| format!("dispatch: Land root unresolved: {Error:?}"))?;

	let mut Ran:Vec<String> = Vec::new();

	let mut Rounds = 0u32;

	let mut Waiting:Vec<String> = Vec::new();

	loop {
		Rounds += 1;

		let Claims = crate::Knowledge::Claim::All(Store)?;

		let mut Needed:Vec<String> = Vec::new();

		Waiting.clear();

		for Each in &Claims {
			let Readiness = Store::Poll::Fn(
				Store,

				&[Store::Poll::Need {
					From:&Each.From,

					Kind:&Each.Kind,

					Variant:&Each.Variant,
				}],
			)?;

			if Readiness.Ready {
				continue;
			}

			Waiting.push(format!("{}({}/{})", Each.Element, Each.From, Each.Kind));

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

			let Status = std::process::Command::new("sh")
				.arg("-c")
				.arg(Command)
				.current_dir(&Root)
				.status()
				.map_err(|Error| {
					format!(
						"dispatch: running `{Command}` for `{Producer}` \
						 failed to start: {Error}"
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

	let Row = Store::Round::Advance(Store)?;

	Ok(Outcome {
		Rounds,

		Ran,

		Waiting,

		Round:Row.Round,

		Settled:Row.Settled,
	})
}
