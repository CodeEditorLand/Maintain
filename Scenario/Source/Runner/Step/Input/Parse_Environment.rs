//! # Scenario::Runner::Step::Input::Parse_Environment: Parses `KEY=VALUE;KEY2=VALUE2` (semicolon or newline separated) into explicit environment entries; a malformed entry is refused.
//!
//! ## Contract
//!
//! - `Fn`: Parses `KEY=VALUE;KEY2=VALUE2` (semicolon or newline separated) into
//!   explicit environment entries; a malformed entry is refused.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Input`; the parent module owns the
//!   shared contract.

/// Parses `KEY=VALUE;KEY2=VALUE2` (semicolon or newline separated) into
/// explicit environment entries; a malformed entry is refused.
pub(in crate::Runner) fn Fn(Text: &str) -> Result<Vec<(String, String)>, String> {
	let mut Entries: Vec<(String, String)> = Vec::new();

	for Part in Text.split(|Character| Character == ';' || Character == '\n') {
		let Trimmed = Part.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Some((Key, Value)) = Trimmed.split_once('=') else {
			return Err(format!(
				"environment entry `{Trimmed}` must be KEY=VALUE"
			));
		};

		let Key = Key.trim();

		if Key.is_empty() {
			return Err(format!("environment entry `{Trimmed}` needs a key"));
		}

		Entries.push((Key.to_string(), Value.trim().to_string()));
	}

	Ok(Entries)
}

use serde_json::Value;
