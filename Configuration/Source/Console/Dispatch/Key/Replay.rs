//! # Console::Dispatch::Key::Replay: replay inputs and state digest
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `replay`
//!   Console command: replay inputs and state digest.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Replay inputs and state digest.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let State = Store::Foundation::Replay::Fn(&Path)?;

	for (Name, Digest) in &State.Inputs {
		println!("{Name} {Digest}");
	}

	println!("state {}", State.Digest);

	Ok(())
}

use std::path::Path;
