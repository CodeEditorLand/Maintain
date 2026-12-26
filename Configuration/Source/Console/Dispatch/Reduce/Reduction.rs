//! # Console::Dispatch::Reduce::Reduction: reductions for one reducer (seq, digest, touches)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `reduction`
//!   Console command: reductions for one reducer (seq, digest, touches).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Reductions for one reducer (seq, digest, touches).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: reduction <reducer>");

		return Ok(());
	}

	let Rows:Vec<_> = Store::Flow::Reduction::Read(&Path)?
		.into_iter()
		.filter(|Each| Each.Reducer == Words[1])
		.collect();

	if Rows.is_empty() {
		println!("reducer `{}` has no reduction yet (reducers)", Words[1]);
	}

	for Each in Rows.iter().rev().take(8) {
		let Short:String = Each.Output_Digest.chars().take(12).collect();

		println!(
			"{} #{} digest={} touches={} [{}]",

			Each.Reducer,

			Each.Seq,

			Short,

			Each.Touches.len(),

			Each.Touches.iter().take(4).cloned().collect::<Vec<_>>().join(", ")
		);
	}

	Ok(())
}

use std::path::Path;
