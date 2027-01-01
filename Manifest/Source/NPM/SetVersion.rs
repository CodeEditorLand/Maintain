//! # Manifest::NPM::SetVersion: write one specifier into one declaration
//!
//! ## Contract
//!
//! - `Fn(File, Group, Name, Version) -> bool`: replace the string value at
//!   `Data[Group][Name]` with `Version`; returns whether the slot existed.
//! - `MUST` write only into an existing package inside an existing object
//!   block.
//! - Refuses a missing or non-object block and a missing package: returns
//!   `false` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not create a block or a package, and does not serialise the file.
//!
//! Because: the document is already parsed, so the edit is a slot assignment
//! rather than a text search.

/// Write one version into one declaration, or refuse when it is absent.
pub fn Fn(
	File: &mut File::NPMFileRow,

	Group: &str,

	Name: &str,

	Version: &str,
) -> bool {
	let Block = match File.Data.get_mut(Group) {
		Some(serde_json::Value::Object(Block)) => Block,

		_ => return false,
	};

	match Block.get_mut(Name) {
		Some(Slot) => {
			*Slot = serde_json::Value::String(Version.to_string());

			true
		},

		None => false,
	}
}

use crate::NPM::File;
