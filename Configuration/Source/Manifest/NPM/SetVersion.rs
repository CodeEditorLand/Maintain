//! # Manifest::NPM::SetVersion: write one specifier into one declaration
//!
//! ## What this is
//!
//! One edit of the parsed document: the specifier of one package inside one
//! dependency block, replaced in place.
//!
//! ## Why it exists
//!
//! The document is already parsed, so the edit is a slot assignment rather
//! than a text search. Keeping it here means the write cannot add a block
//! or a package that the file did not already declare.
//!
//! ## What it refuses
//!
//! - A new declaration: the package must already exist in the block, or the
//!   answer is a refusal.
//! - A missing block: a group the file does not carry is refused, never
//!   created.
//! - A non-object block: a block that is not a JSON object is refused, so a
//!   malformed manifest is reported rather than rewritten.

use crate::Manifest::NPMFile;

/// Write one version into one declaration, or refuse when it is absent.
pub fn Fn(
	File:&mut NPMFile::Struct,

	Group:&str,

	Name:&str,

	Version:&str,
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
