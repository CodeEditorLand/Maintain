//! # Console::Dispatch::Key::Replayturns: re-execute a recorded session's model turns and compare digests: replayturns <session>
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `replayturns`
//!   Console command: re-execute a recorded session's model turns and compare
//!   digests: replayturns <session>.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Re-execute a recorded session's model turns and compare digests: replayturns
/// <session>.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	if Words.len() < 2 {
		println!("usage: replayturns <session>");

		return Ok(());
	}

	let Session = Words[1].to_string();

	let Turns = M!(Store::Knowledge::Turn::Read(&Path) |> Default);

	let mut Watched = 0usize;

	let mut Match = 0usize;

	let mut Diff = 0usize;

	for Each in Turns
		.iter()
		.filter(|Each| Each.Session == Session && Each.Side == "Model")
	{
		let mut Line: Vec<&str> = Vec::new();

		Line.push(Each.Form.as_str());

		for Arg in &Each.Args {
			Line.push(Arg.as_str());
		}

		let Outcome = crate::Console::Dispatch::Fn(&Path, &Line, &mut Watched);

		let After = M!(Store::Foundation::Replay::Fn(&Path).map(|One| One.Digest) |> Default);

		if After == Each.Output_Digest {
			Match += 1;
		} else {
			Diff += 1;

			println!(
				"  mismatch {}#{} {} after={} recorded={}",
				Each.Session, Each.Seq, Each.Form, After, Each.Output_Digest
			);
		}

		match Outcome {
			Err(Why) => {
				println!("  error {}: {}", Each.Form, Why);
			},

			Ok(_) => {},
		}
	}

	println!("replay {}: {} match(es), {} mismatch(es)", Session, Match, Diff);

	Ok(())
}

use std::path::Path;
