//=============================================================================//
// File Path: Element/Maintain/Source/Interface/List.rs
//=============================================================================//
// Module: List
//
// Brief Description: One manifest as the inventory reports it.
//
// WHY THIS EXISTS:
// ================
//
// The inventory answers one question per manifest: which ecosystem owns it,
// where it sits, and what it calls itself and its version. Keeping those
// four facts in one row means the table is the value, so the count printed
// below it can never disagree with the rows above it.
//
// WHAT IT REFUSES:
// ================
//
// - A default name: a manifest that declares no name or no version carries
//   none, so the row prints a dash instead of an invented word.
// - A registry answer: the row reports what the manifest declares, or the
//   workspace version it inherits, never what a registry would supply.
// - Behaviour: reading and classifying live under `Function`.
//=============================================================================//

use std::path::PathBuf;

use crate::Interface::Manifest::Kind::Kind;

/// One manifest as the inventory reports it.
#[derive(Debug, Clone)]
pub struct ListRow {
	/// Which ecosystem owns the manifest.
	pub Kind:Kind,

	/// The absolute path of the manifest file.
	pub Path:PathBuf,

	/// The name the manifest declares, or none when it declares none.
	pub Name:Option<String>,

	/// The version the manifest declares, or none when it declares none.
	pub Version:Option<String>,
}
