//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Manifest/CargoFile.rs
//=============================================================================//
// Module: CargoFile
//
// Brief Description: A `Cargo.toml` split into lines and its entries.
//
// WHY THIS EXISTS:
// ================
//
// A Cargo write has to leave every byte it did not decide alone: comments,
// key order, tabs, the features list beside a version, and an inline table
// that spans several lines. A parsed document cannot promise that, so the
// file is kept as the lines it was read from and a write replaces one token
// inside one of them. The entries are a view over those same lines, not a
// second copy of the file.
//
// WHAT IT REFUSES:
// ================
//
// - A parsed tree: a TOML round-trip would reorder and reformat, which is
//   the one thing a version write may not do.
// - A detached entry list: every entry indexes into `Lines`, so a write
//   cannot point at a line the file does not have.
// - An owner: the file does not know whether it is a workspace root, a
//   member or neither, because that is a question about the tree.
//=============================================================================//

use std::path::PathBuf;

use crate::Interface::Manifest::CargoEntry::CargoEntry;

/// A `Cargo.toml` split into lines and the entries found in them.
#[derive(Debug, Clone)]
pub struct CargoFile {
	/// The absolute path of the file.
	pub Path:PathBuf,

	/// The file split on `\n`, so joining them reproduces it exactly.
	pub Lines:Vec<String>,

	/// Every dependency declaration the scanner recognised.
	pub Entries:Vec<CargoEntry>,
}
