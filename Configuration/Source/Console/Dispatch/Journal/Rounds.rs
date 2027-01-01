//! # Console::Dispatch::Journal::Rounds: Round rows: round, input digest, state hash, settled
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `rounds`
//!   Console command: Round rows: round, input digest, state hash, settled.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Round rows: round, input digest, state hash, settled.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	for Each in Store::Flow::Round::Read(&Path)? {
		let Input: String = Each.Input.chars().take(12).collect();

		let State: String = Each.State.chars().take(12).collect();

		println!(
			"round {} input={Input} state={State} settled={}",
			Each.Round, Each.Settled
		);
	}

	Ok(())
}

use std::path::Path;
