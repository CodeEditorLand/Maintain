//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Manifest/NPMFile.rs
//=============================================================================//
// Module: NPMFile
//
// Brief Description: A `package.json` as text and as parsed data.
//
// WHY THIS EXISTS:
// ================
//
// A `package.json` is JSON, so the honest way to rewrite one is to parse
// it, change one value and serialise it again with the indentation the
// repository already uses. That leaves no room for a line scanner, but it
// does mean the file must keep the text it was read from: a write that
// produced identical text must not touch the disk, and only the original
// can prove that.
//
// WHAT IT REFUSES:
// ================
//
// - A lenient parse: the value is strict JSON. A JSON5 manifest - comments,
//   trailing commas - is refused by the reader instead of being rewritten
//   into something the repository never wrote.
// - A typed schema: the document is a generic value, so a key this crate
//   does not know survives the round trip untouched.
// - An owner: the file does not know which blocks are dependency blocks,
//   because that vocabulary belongs to the reader.
//=============================================================================//

use std::path::PathBuf;

/// A `package.json` as text and as parsed data.
#[derive(Debug, Clone)]
pub struct NPMFile {
	/// The absolute path of the file.
	pub Path:PathBuf,

	/// The text the file held when it was read.
	pub Text:String,

	/// The parsed document, which a write replaces wholesale.
	pub Data:serde_json::Value,
}
