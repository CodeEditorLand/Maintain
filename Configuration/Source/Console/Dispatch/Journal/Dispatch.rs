//! # Console::Dispatch::Journal::Dispatch: run the producer builds the claims say are needed: dispatch [cap]
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `dispatch`
//!   Console command: run the producer builds the claims say are needed:
//!   dispatch [cap].
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Run the producer builds the claims say are needed: dispatch [cap].
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Outcome = crate::Knowledge::Dispatch::Fn::Fn(
		&Path,

		Words.get(1).and_then(|Each| Each.parse::<u32>().ok()).unwrap_or(8),
	)?;

	println!(
		"dispatch	{} round(s), {} producer(s) ran, {} claim(s) waiting",

		Outcome.Rounds,

		Outcome.Ran.len(),

		Outcome.Waiting.len()
	);

	println!("  round    {} settled={}", Outcome.Round, Outcome.Settled);

	for Each in &Outcome.Ran {
		println!("  ran      {Each}");
	}

	for Each in &Outcome.Waiting {
		println!("  waiting  {Each}");
	}

	Ok(())
}

use std::path::Path;
