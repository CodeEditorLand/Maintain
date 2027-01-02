//! # Scenario::Runner::Step::Assertion::Write_Outcome: Writes one outcome document as pretty JSON with a trailing newline.
//!
//! ## Contract
//!
//! - `Fn`: Writes one outcome document as pretty JSON with a trailing newline.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Assertion`; the parent module owns
//!   the shared contract.

/// Writes one outcome document as pretty JSON with a trailing newline.
pub(in crate::Runner) fn Fn(
	Outcome: &Assertion::Outcome::Struct,

	At: &Path,
) -> Result<(), String> {
	let mut Text = serde_json::to_string_pretty(Outcome)
		.map_err(|Error| format!("outcome JSON: {Error}"))?;

	Text.push('\n');

	Hosted::File::Writes::WriteAtomic::Fn(At, &Text)
}

use std::path::Path;

use crate::Assertion;
