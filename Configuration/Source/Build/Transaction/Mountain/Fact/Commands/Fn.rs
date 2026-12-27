//! # Build::Transaction::Mountain::Fact::Commands::Fn: Render the command registry from the fact file.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: parses `commands.json` into
//!   `Store::Contract::Command::Type` rows, drops rows with an empty `ID` (the
//!   store contract refuses a command without an id), and renders through
//!   `Store::Build::Emit::Command_Registry::Fn`, which sorts and deduplicates
//!   by `(ID, Side)` and emits `DIGEST`, `COUNT`, `ALL`, `Known` and the `ID`
//!   constants for every current command id.
//! - `MUST` emit every current command id the fact carries: the row list is the
//!   fact file, never a hand-written subset and never the legacy store.
//! - Refuses an unreadable or unparsable fact file with a message naming it.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitCommands` owns the path and write.
//! - Rows with an empty id are not commands and are dropped.

/// Render the command registry from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed, or the
/// renderer's refusal.
pub fn Fn(At:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(At)
		.map_err(|Why| format!("{}: {Why}", At.display()))?;

	let mut Rows:Vec<Store::Contract::Command::Type> =
		serde_json::from_str(&Text)
			.map_err(|Why| format!("{}: {Why}", At.display()))?;

	Rows.retain(|Each| !Each.ID.is_empty());

	Store::Build::Emit::Command_Registry::Fn(&Rows)
		.map_err(|Why| format!("{}: {Why}", At.display()))
}

use std::path::Path;
