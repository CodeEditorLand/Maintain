//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Manifest/Kind.rs
//=============================================================================//
// Module: Kind
//
// Brief Description: Which ecosystem owns one manifest.
//
// WHY THIS EXISTS:
// ================
//
// Discovery finds a file by name, and every later step has to know which
// vocabulary that name belongs to: a Cargo section, an npm block, a Python
// requirement. Spelling that as a variant means the writer cannot be handed
// a `Cargo.toml` and asked for a `dependencies` block, and the report
// cannot invent a fourth word for a file it does not understand.
//
// WHAT IT REFUSES:
// ================
//
// - A string: a caller that typed `"cargo"` would be a second vocabulary
//   beside this one.
// - A catch-all: there is no `Other`, so an unclassified file never becomes
//   a manifest and never reaches the writer.
// - Behaviour: the word a report prints is decided where the report is
//   printed, not here. Only the parser's spelling is derived from the
//   variant names.
//=============================================================================//

use clap::ValueEnum;

/// Which ecosystem owns one manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Kind {
	/// A `Cargo.toml`, whose entries live in dependency sections.
	Cargo,

	/// A `package.json`, whose entries live in dependency blocks.
	NPM,

	/// A `pyproject.toml`, whose entries sit in a sibling requirements file.
	Python,
}
