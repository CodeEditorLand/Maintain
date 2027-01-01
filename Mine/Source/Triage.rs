//! # Mine::Triage: ignore every unclaimed mined motif
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Why>) -> Result<String, String>`: record an `Ignore`
//!   decision for every unclaimed motif and claim it, then write the decision
//!   list and the mined rows.
//! - `MUST` never silently skip a motif (mechanism: every unclaimed row gets a
//!   decision and `Claimed = true`).
//! - Refuses a read, write or reducer failure as `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Replaces an existing decision with the same ID; does not keep history.
//! - Runs the `Key::Collect` reducer after writing.

/// Triage every unclaimed mined motif: record an `Ignore` decision for each
/// and claim it, then write the decision list and the mined rows. A motif is
/// never silently skipped.
///
/// # Errors
///
/// Returns an error string when reading or writing the decisions or mined
/// rows, or running the reducer, fails.
pub fn Fn(Store: &Path, Why: &str) -> Result<String, String> {

	let mut Mined = Store::Knowledge::Mined::Read(Store)?;

	let mut Decisions = M!(Store::Workflow::Decision::Read(Store) |> Default);

	let mut Count = 0usize;

	for Row in &mut Mined {
		if Row.Claimed {
			continue;
		}

		let Decision = super::IgnoreRow::Fn(&Row.Motif, Why);

		match Decisions.iter().position(|Each| Each.ID == Decision.ID) {
			Some(Index) => Decisions[Index] = Decision,

			None => Decisions.push(Decision),
		}

		Row.Claimed = true;

		Count += 1;
	}

	Store::Workflow::Decision::Write(Store, &Decisions)?;

	Store::Knowledge::Mined::Write(Store, &Mined)?;

	let Keys = Store::Flow::Reducer::Run::Fn(Store, "Key::Collect")?;

	Ok(format!("triage\tignored={Count} {Keys}"))
}

use std::path::Path;
