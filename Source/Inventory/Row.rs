//! # Inventory::Row: one manifest as the inventory reports it
//!
//! ## What this is
//!
//! One row of the table: the ecosystem that owns the manifest, the absolute
//! path of the file, and the name and version it declares.
//!
//! ## Why it exists
//!
//! The inventory answers one question per manifest: which ecosystem owns it,
//! where it sits, and what it calls itself and its version. Keeping those
//! four facts in one row means the table is the value, so the count printed
//! below it can never disagree with the rows above it.
//!
//! ## What it refuses
//!
//! - A default name: a manifest that declares no name or no version carries
//!   none, so the row prints a dash instead of an invented word.
//! - A registry answer: the row reports what the manifest declares, or the
//!   workspace version it inherits, never what a registry would supply.
//! - Behaviour: reading and classifying live under the child modules.

use std::path::PathBuf;

use crate::Manifest::Kind;

/// One manifest as the inventory reports it.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Which ecosystem owns the manifest.
	pub Kind:Kind::Enum,

	/// The absolute path of the manifest file.
	pub Path:PathBuf,

	/// The name the manifest declares, or none when it declares none.
	pub Name:Option<String>,

	/// The version the manifest declares, or none when it declares none.
	pub Version:Option<String>,
}
