//! # Console::Dispatch::Action::Admit_Refuse_Retire: admit, refuse or retire a candidate
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: admits, refuses or
//!   retires a candidate named by `Words[1]` (the status is chosen from
//!   `Words[0]`); prints the candidate or the refusal.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Admit, refuse or retire a candidate.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Form = Words[0];

	let Status = match Form {
		"admit" => "Admitted",

		"refuse" => "Refused",

		_ => "Retired",
	};

	if Words.len() < 2 {
		println!("usage: {Form} <candidate>");

		return Ok(());
	}

	match match Status {
		"Admitted" => {
			let Digest = M!(Store::Foundation::Replay::Fn(&Path).map(|One| One.Digest) |> Default);

			Store::Knowledge::Candidate::Admit::Fn(
				&Path, Words[1], "review", &Digest, &Digest,
			)
		},

		_ => {
			Store::Knowledge::Candidate::Transition::Fn(&Path, Words[1], Status)
		},
	} {
		Ok(One) => {
			println!(
				"candidate {} -> {} tool={} input={}",
				One.ID, One.Status, One.Tool, One.Input
			)
		},

		Err(Why) => println!("{Why}"),
	}

	Ok(())
}

use std::path::Path;
