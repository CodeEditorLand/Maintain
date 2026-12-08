//! # Derive::Runtime::Extract: read an acquisition cache
//!
//! ## What this is
//!
//! Reads SideCar's `Cache.json` into runtime entries: `<arch>/NODE/<major>` keys
//! and `v<full>` values.
//!
//! ## Why it exists
//!
//! The cache is the only local statement of what a construction could execute.
//! Reading it as data - rather than listing directories - is what lets a
//! resolution distinguish "Node 24" from "Node 24.22.3".
//!
//! ## What it refuses
//!
//! - A directory listing: the key states a major, the value states the patch.
//! - A missing cache: absent or malformed is a refusal, not an empty result.

use super::Project::Entry;
use crate::Runtime::Error::{Enum, Result::Type};

/// Read every cache entry.
pub fn Fn(Text:&str, Path:&str) -> Type<Vec<Entry::Struct>> {
	let Value:serde_json::Value = match serde_json::from_str(Text) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(Enum::Refused(format!("{Path}: not JSON: {Each}")));
		},
	};

	let Entries = match Value.get("Entries").and_then(|Each| Each.as_object()) {
		Some(Each) => Each,

		None => {
			return Err(Enum::Refused(format!("{Path}: no `Entries` object")));
		},
	};

	let mut Out:Vec<Entry::Struct> = Vec::new();

	for (Key, Value) in Entries {
		let Version = match Value.as_str() {
			Some(Each) => Each.trim_start_matches('v').to_string(),

			None => continue,
		};

		let Segments:Vec<&str> = Key.split('/').collect();

		if Segments.len() != 3 || Segments[1] != "NODE" {
			continue;
		}

		let Major = match Segments[2].parse::<u32>() {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		Out.push(Entry::Struct {
			Arch:Segments[0].to_string(),

			Major,

			Version,
		});
	}

	Out.sort_by(|Left, Right| {
		Left.Arch
			.cmp(&Right.Arch)
			.then(Left.Major.cmp(&Right.Major))
	});

	Ok(Out)
}
