//! # Console::Dispatch::Action::Review: review worklist: proposed candidates and unclaimed mined motifs
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `review`
//!   Console command: review worklist: proposed candidates and unclaimed mined
//!   motifs.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Review worklist: proposed candidates and unclaimed mined motifs.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Candidates = M!(Store::Knowledge::Candidate::Read(&Path) |> Default);

	let Proposed:Vec<_> =
		Candidates.iter().filter(|Each| Each.Status == "Proposed").collect();

	println!(
		"review: {} proposed, {} admitted candidate(s)",

		Proposed.len(),

		Candidates.iter().filter(|Each| Each.Status == "Admitted").count()
	);

	for Each in &Proposed {
		println!(
			"  {:<28} kind={:<8} score={} subject={} gate={}",

			Each.ID, Each.Kind, Each.Score, Each.Subject, Each.Gate
		);
	}

	let Mined = M!(Store::Knowledge::Mined::Read(&Path) |> Default);

	let mut Open = crate::Mine::Unclaimed::Fn(&Mined);

	Open.truncate(10);

	println!("review: {} unclaimed mined motif(s), top:", Open.len());

	for Each in &Open {
		println!(
			"  {:<32} count={} modules={} sample={}",

			Each.Motif, Each.Count, Each.Modules, Each.Sample
		);
	}

	Ok(())
}

use std::path::Path;
