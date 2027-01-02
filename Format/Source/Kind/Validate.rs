//! # Format::Kind::Validate: invariants over the one pass declaration
//!
//! ## Contract
//!
//! - `Fn(Rows: &[Pass::Row]) -> Result<(), String>`: refuse a repeated pass, an
//!   empty CLI name, a report rank that is outside the row count or repeated,
//!   a native phase named without a native rule, a row with neither a rule
//!   nor a program nor a walk pairing, and a `Beside` pairing with no
//!   extension.
//! - `MUST` accept the authored `Kind::Pass::Rows`; negative controls pass
//!   mutated slices.
//!
//! ## Limits
//!
//! - Pure declaration invariants; it does not run a pass or read the
//!   filesystem.

/// Validate one pass declaration row slice.
///
/// # Errors
///
/// Returns the first violated declaration invariant as a message.
pub fn Fn(Rows: &[super::Pass::Row]) -> Result<(), String> {
	let mut Seen_Kinds: Vec<super::FormatKindEnum> = Vec::new();

	let mut Seen_Ranks: Vec<bool> = vec![false; Rows.len()];

	for Row in Rows {
		if Row.Name.trim().is_empty() {
			return Err(format!(
				"pass declaration: `{:?}` has no CLI name",
				Row.Kind
			));
		}

		if Seen_Kinds.contains(&Row.Kind) {
			return Err(format!(
				"pass declaration: `{}` is declared twice",
				Row.Name
			));
		}

		Seen_Kinds.push(Row.Kind);

		let Rank = Row.Show_Order as usize;

		if Rank >= Rows.len() || Seen_Ranks[Rank] {
			return Err(format!(
				"pass declaration: `{}` has a missing or repeated show order {}",
				Row.Name, Row.Show_Order
			));
		}

		Seen_Ranks[Rank] = true;

		if Row.Native.is_none() && Row.Native_Phase != 0 {
			return Err(format!(
				"pass declaration: `{}` names a native phase without a native rule",
				Row.Name
			));
		}

		if Row.Native.is_none()
			&& Row.External.is_none()
			&& Row.Pairing == super::Pass::Pairing::Owned
		{
			return Err(format!(
				"pass declaration: `{}` has no dispatch and is never run",
				Row.Name
			));
		}

		if let super::Pass::Pairing::Beside(Extensions) = &Row.Pairing {
			if Extensions.is_empty()
				|| Extensions.iter().any(|Each| Each.is_empty())
			{
				return Err(format!(
					"pass declaration: `{}` pairs beside an empty extension",
					Row.Name
				));
			}
		}
	}

	Ok(())
}
