//! # Console::Dispatch::Row::Candidates: Candidate rows: id, subject, kind, status, gate (optional filter)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `candidates`
//!   Console command: Candidate rows: id, subject, kind, status, gate (optional
//!   filter).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Candidate rows: id, subject, kind, status, gate (optional filter).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Filter = Words.get(1).cloned();

	let Rows = M!(Store::Knowledge::Candidate::Read(&Path) |> Default);

	println!("{} candidate(s)", Rows.len());

	for Each in Rows.iter().filter(|Each| {
		match &Filter {
			Some(Needle) => {
				Each.Subject.contains(&Needle[..])

					|| Each.ID.contains(&Needle[..])
			},

			None => true,
		}
	}) {
		println!(
			"{:<28} status={:<8} kind={:<8} subject={} gate={}",

			Each.ID, Each.Status, Each.Kind, Each.Subject, Each.Gate
		);
	}

	Ok(())
}

use std::path::Path;
