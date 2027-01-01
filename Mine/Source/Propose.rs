//! # Mine::Propose: propose up to three unclaimed motifs
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Mined>, <Candidates>, <DryRun>) -> Result<Vec<String>,
//!   String>`: propose up to three unclaimed motifs not already candidates;
//!   `DryRun` writes nothing.
//! - `MUST NOT` write under `DryRun` (mechanism: the `if !DryRun` guard).
//! - Refuses a failed candidate write as `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Caps at three proposals per round.
//! - Deduplicates against existing candidate IDs only (`motif-<Motif>`).

/// Propose up to three unclaimed motifs that are not already candidates.
/// With `DryRun`, the ids are returned and nothing is written.
///
/// # Errors
///
/// Returns an error string when writing a proposed candidate fails.
pub fn Fn(
	Store: &Path,

	Mined: &[Store::Knowledge::Mined::Type],

	Candidates: &[Store::Knowledge::Candidate::Type],

	DryRun: bool,
) -> Result<Vec<String>, String> {

	let mut Proposed = Vec::new();

	for Each in super::Unclaimed::Fn(Mined)
		.iter()
		.filter(|Each| {
			let ID = format!("motif-{}", Each.Motif);

			!Candidates.iter().any(|One| One.ID == ID)
		})
		.take(3)

	{
		let ID = format!("motif-{}", Each.Motif);

		if !DryRun {
			let Evidence = vec![format!(
				"count={} modules={} sample={}",

				Each.Count, Each.Modules, Each.Sample
			)];

			Store::Knowledge::Candidate::Propose::Fn(
				Store,

				&ID,

				&Each.Motif,

				"FactKind",

				"mined",

				&Evidence,

				"Rest-facts",
			)?;
		}

		Proposed.push(ID);
	}

	Ok(Proposed)
}

use std::path::Path;
