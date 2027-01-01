//! # Mine::Promote: promote an admitted FactKind candidate
//!
//! ## Contract
//!
//! - `Fn(<Store>, <ID>) -> Result<String, String>`: promote an admitted
//!   `FactKind` candidate, claim its motif and refresh keys.
//! - Refuses a candidate that is absent, not `FactKind` or not `Admitted` as
//!   `Err` (mechanism: `Result`).
//! - `MUST` claim the motif and run the `Key::Collect` reducer after writing
//!   the row (mechanism: `Mined::Claim` + `Reducer::Run`).
//!
//! ## Limits
//!
//! - Writes one fixed `FactKind` shape (`CallExpression`, `ID`, `both`).
//! - Replaces an existing `FactKind` row with the same ID.

/// Promote an admitted `FactKind` candidate: write the `FactKind` row, claim
/// the mined motif, and refresh the derived keys. A candidate that is not an
/// admitted `FactKind` is refused.
///
/// # Errors
///
/// Returns an error string when the candidate is absent, not a `FactKind`,
/// not `Admitted`, or when writing or reducing fails.
pub fn Fn(Store: &Path, ID: &str) -> Result<String, String> {

	let Candidates = Store::Knowledge::Candidate::Read(Store)?;

	let One =
		M!(Let_Some(Candidates.iter().find(|Each| Each.ID == ID), One, {
			return Err(format!("candidate `{ID}` is absent"));
		}));

	if One.Kind != "FactKind" {
		return Err(format!("candidate `{ID}` is not a FactKind"));
	}

	if One.Status != "Admitted" {
		return Err(format!(
			"candidate `{ID}` is not admitted (status `{}`)",

			One.Status
		));
	}

	let Motif = One.Subject.clone();

	let Row = Store::Knowledge::FactKind::Type {
		Arg: String::from("0"),

		Callee: Motif.clone(),

		Claimed: true,

		Derivation: String::from("mined"),

		Field: vec![
			String::from("ID"),

			String::from("Module"),

			String::from("Line"),
		],

		Form: String::from("Any"),

		ID: Motif.clone(),

		Key: String::from("ID"),

		Node: String::from("CallExpression"),

		Side: String::from("both"),

		Value: String::from("Literal"),
	};

	let mut Rows = M!(Store::Knowledge::FactKind::Read(Store) |> Default);

	match Rows.iter().position(|Each| Each.ID == Row.ID) {
		Some(Index) => Rows[Index] = Row,

		None => Rows.push(Row),
	}

	Store::Knowledge::FactKind::Write(Store, &Rows)?;

	Store::Knowledge::Mined::Claim(Store, &Motif)?;

	let Keys = Store::Flow::Reducer::Run::Fn(Store, "Key::Collect")?;

	Ok(format!("promoted\tcandidate={ID} factkind={Motif} claimed=true {Keys}"))
}

use std::path::Path;
