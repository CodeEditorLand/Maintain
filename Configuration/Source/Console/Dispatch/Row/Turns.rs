//! # Console::Dispatch::Row::Turns: Turn rows: session, seq, side, form, digests (optional session filter)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `turns`
//!   Console command: Turn rows: session, seq, side, form, digests (optional
//!   session filter).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Turn rows: session, seq, side, form, digests (optional session filter).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).cloned();

	let Rows = M!(Store::Knowledge::Turn::Read(&Path) |> Default);

	for Each in Rows.iter().filter(|Each| {
		match &Filter {
			Some(Session) => &Each.Session == Session,

			None => true,
		}
	}) {
		println!(
			"{}#{} side={} form={} args={} input={} output={} \
			 verdict={}",
			Each.Session,

			Each.Seq,

			Each.Side,

			Each.Form,

			Each.Args.join(" "),

			Each.Input_Digest,

			Each.Output_Digest,

			Each.Verdict
		);
	}

	Ok(())
}

use std::path::Path;
