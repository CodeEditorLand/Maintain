//=============================================================================//
// File Path: Element/Maintain/Source/Function/Manifest/NPM.rs
//=============================================================================//
// Module: NPM
//
// Brief Description: Parse and rewrite the entries of a `package.json`.
//
// WHY THIS EXISTS:
// ================
//
// A `package.json` is JSON, so it has no comments and no formatting worth
// preserving beyond indentation. That makes the honest rewrite a parse, one
// value changed, and a serialisation with the indentation the repository
// already uses - a tab here - plus the trailing newline a text file is
// expected to end with. Re-serialising also normalises whatever key order
// the parser produced, which is the form the formatter in this tree emits.
//
// WHAT IT REFUSES:
// ================
//
// - A lenient parse: strict JSON only. A JSON5 manifest is answered with
//   none, so a file carrying comments is reported as unreadable instead of
//   being rewritten into a form its author never wrote.
// - A new declaration: an entry is written only where the block already
//   declares the package, so a rewrite cannot add a dependency.
// - A blind write: the file is written only when the text actually
//   changed, so a pass that decided nothing leaves the tree untouched.
//=============================================================================//

use std::{fs, path::Path};

use serde::Serialize;

use crate::Interface::{
	Error::{Error, Result},
	Manifest::{NPMEntry::NPMEntry, NPMFile::NPMFile},
};

/// The dependency blocks a `package.json` may declare.
const Groups:[&str; 4] = [
	"dependencies",
	"devDependencies",
	"optionalDependencies",
	"peerDependencies",
];

/// Read one `package.json`, or none when it is not strict JSON.
pub fn Read(At:&Path) -> Result<Option<NPMFile>> {
	let Text = fs::read_to_string(At).map_err(|Cause| {
		Error::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	match serde_json::from_str::<serde_json::Value>(&Text) {
		Ok(Data) => Ok(Some(NPMFile {
			Path: At.to_path_buf(),
			Text,
			Data,
		})),

		Err(_) => Ok(None),
	}
}

/// Every declared dependency of one package, flattened.
pub fn Entries(File:&NPMFile) -> Vec<NPMEntry> {
	let mut Out:Vec<NPMEntry> = Vec::new();

	for Group in Groups {
		let Some(Block) = File.Data.get(Group) else {
			continue;
		};

		let Some(Block) = Block.as_object() else {
			continue;
		};

		for (Name, Version) in Block {
			match Version.as_str() {
				Some(Version) => Out.push(NPMEntry {
					Group: Group.to_string(),
					Name: Name.clone(),
					Version: Version.to_string(),
				}),

				None => {}
			}
		}
	}

	Out
}

/// Write one version into one declaration, or refuse when it is absent.
pub fn SetVersion(
	File:&mut NPMFile,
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
		}

		None => false,
	}
}

/// Write the file back, and report whether the text changed.
pub fn Write(File:&NPMFile) -> Result<bool> {
	let Next = Render(&File.Data)?;

	if Next == File.Text {
		return Ok(false);
	}

	fs::write(&File.Path, Next).map_err(|Cause| {
		Error::Manifest(format!("{}: {}", File.Path.display(), Cause))
	})?;

	Ok(true)
}

/// Serialise a document with tab indentation and one trailing newline.
fn Render(Data:&serde_json::Value) -> Result<String> {
	let mut Out:Vec<u8> = Vec::new();

	let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"\t");

	let mut Writer =
		serde_json::Serializer::with_formatter(&mut Out, Formatter);

	Data.serialize(&mut Writer)
		.map_err(|Cause| Error::Manifest(Cause.to_string()))?;

	let mut Text = String::from_utf8(Out)
		.map_err(|Cause| Error::Manifest(Cause.to_string()))?;

	Text.push('\n');

	Ok(Text)
}
