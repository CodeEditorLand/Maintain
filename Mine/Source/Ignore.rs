//! # Mine::Ignore: ignore one mined motif
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Motif>, <Why>) -> Result<String, String>`: record an
//!   `Ignore` decision for one motif and claim it.
//! - `MUST` record a decision rather than silently skipping (mechanism:
//!   `IgnoreRow::Fn` + `Decision::Write`).
//! - Refuses a decision read/write, claim or reducer failure as `Err`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Replaces an existing decision with the same ID; does not keep history.
//! - Runs the `Key::Collect` reducer after writing.

/// Record an `Ignore` decision for a mined motif that is not a fact kind and
/// claim it so the review frontier moves past it. A rejected motif is a
/// recorded decision, never a silent skip.
///
/// # Errors
///
/// Returns an error string when reading or writing decisions, claiming the
/// motif, or running the reducer fails.
pub fn Fn(Store: &Path, Motif: &str, Why: &str) -> Result<String, String> {

	let mut Rows = M!(Store::Workflow::Decision::Read(Store) |> Default);

	let Row = super::IgnoreRow::Fn(Motif, Why);

	let ID = Row.ID.clone();

	match Rows.iter().position(|Each| Each.ID == Row.ID) {
		Some(Index) => Rows[Index] = Row,

		None => Rows.push(Row),
	}

	Store::Workflow::Decision::Write(Store, &Rows)?;

	Store::Knowledge::Mined::Claim(Store, Motif)?;

	let Keys = Store::Flow::Reducer::Run::Fn(Store, "Key::Collect")?;

	Ok(format!("ignored\tdecision={ID} motif={Motif} {Keys}"))
}

use std::path::Path;
