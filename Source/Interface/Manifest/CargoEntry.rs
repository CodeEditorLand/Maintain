//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Manifest/CargoEntry.rs
//=============================================================================//
// Module: CargoEntry
//
// Brief Description: One dependency declaration of a `Cargo.toml`.
//
// WHY THIS EXISTS:
// ================
//
// A `Cargo.toml` declares a dependency in one of two spellings - a bare
// string, or an inline table with a `version` key - and a write has to
// reach the second one without disturbing the keys beside it. The scanner
// therefore records where the declaration is, not what the whole file
// means: the section it sits in, the version it names, whether that version
// was already pinned, and the line it starts on.
//
// WHAT IT REFUSES:
// ================
//
// - A rewritten file: the entry points at a line, so a write replaces one
//   token instead of re-serialising a document.
// - A guessed version: `Version` is empty when the declaration carries no
//   `version` key, and a write refuses rather than inventing one.
// - A semantic version: the value is the string the file holds, marker and
//   all, so `Exact` is a separate fact and not a parsed prefix.
//=============================================================================//

/// One dependency declaration of a `Cargo.toml`.
#[derive(Debug, Clone)]
pub struct CargoEntry {
	/// The dependency name, as the key of the declaration.
	pub Name:String,

	/// The section header the declaration sits under.
	pub Section:String,

	/// The version string the declaration names, if it names one.
	pub Version:Option<String>,

	/// Whether the version was already pinned with a leading `=`.
	pub Exact:bool,

	/// The zero-based line the declaration starts on.
	pub Line:usize,
}
