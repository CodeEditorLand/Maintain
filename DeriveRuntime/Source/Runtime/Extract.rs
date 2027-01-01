//! # DeriveRuntime::Runtime::Extract: read an acquisition cache
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Type<Vec<Entry::ProjectEntryRow>>`: parse
//!   SideCar's `Cache.json` text into runtime entries sorted by `Arch` then
//!   `Major`; each `<arch>/NODE/<major>` key with a string value yields one
//!   entry with the value's leading `v` removed.
//! - `MUST` return the entries sorted by architecture and major version
//!   (mechanism: `sort_by`).
//! - Refuses a text that is not JSON or lacks an `Entries` object (mechanism:
//!   `Enum::Refused` returned from `Fn`).
//!
//! ## Limits
//!
//! - Skips a key that is not exactly three `/`-separated segments with `NODE`
//!   in the middle, a value that is not a string, and a segment that is not a
//!   `u32` major; a skipped key is not an error.
//! - Does not read the file; the caller supplies the cache text.
//! - Does not record an artifact digest; the value is a version string.
//!
//! Because: the cache is the only local statement of what a construction could
//! execute, and reading it as data distinguishes "Node 24" from "Node
//! 24.22.3".

/// Read every cache entry.
///
/// # Errors
///
/// Returns `Enum::Refused` when `Text` is not JSON or has no `Entries` object.
pub fn Fn(
	Text: &str,

	Path: &str,
) -> ErrorResultType<Vec<Entry::ProjectEntryRow>> {
	let Value: serde_json::Value =
		M!(Take_Ok(serde_json::from_str(Text), Each, Each, {
			return Err(RuntimeErrorEnum::Refused(format!(
				"{Path}: not JSON: {Each}"
			)));
		}));

	let Entries =
		M!(Take_Some_Or(M!(Value |> Key("Entries") |> Objected), Each, {
			return Err(RuntimeErrorEnum::Refused(format!(
				"{Path}: no `Entries` object"
			)));
		}));

	let mut Out: Vec<Entry::ProjectEntryRow> = Vec::new();

	for (Key, Value) in Entries {
		let Version = match Value.as_str() {
			Some(Each) => Each.trim_start_matches('v').to_string(),

			None => continue,
		};

		let Segments: Vec<&str> = Key.split('/').collect();

		if Segments.len() != 3 || Segments[1] != "NODE" {
			continue;
		}

		let Major =
			M!(Take_Ok_Or(Segments[2].parse::<u32>(), Each, _, continue));

		Out.push(Entry::ProjectEntryRow {
			Arch: Segments[0].to_string(),

			Major,

			Version,
		});
	}

	Out.sort_by(|Left, Right| {
		Left.Arch.cmp(&Right.Arch).then(Left.Major.cmp(&Right.Major))
	});

	Ok(Out)
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use super::Project::Entry;
