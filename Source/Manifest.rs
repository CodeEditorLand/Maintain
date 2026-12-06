//! # Manifest: one declared dependency file and the entries it holds
//!
//! ## What this is
//!
//! The shape of one dependency file a pass may rewrite: where it sits,
//! which ecosystem owns it, whether it is vendored, and the child modules
//! that read and write each of the three vocabularies.
//!
//! ## Why it exists
//!
//! The update pass works on three files that mean the same thing in three
//! vocabularies: a `Cargo.toml` dependency section, a `package.json`
//! dependency block and a `pyproject.toml`. Discovery answers where those
//! files are; this context answers what one of them is once it is found, so
//! the scanner, the writer and the report all speak one type instead of
//! passing raw lines and parsed JSON around.
//!
//! ## What it refuses
//!
//! - A relative path: `Path` is absolute, so a verb can open it from any
//!   working directory.
//! - A scope spelling: `Scope` is the directory relative to the Land root with
//!   forward slashes, decided once at discovery, never re-derived.
//! - A guess at the boundary: `Dependent` is recorded by discovery, so no later
//!   verb decides for itself whether a path is vendored.
//! - A fourth kind: `Kind::Enum` names every ecosystem the pass understands, so
//!   a file it cannot classify never becomes a manifest.
//!
//! Exports: `Struct`, the entry shape; its relations are the child modules.

use std::path::PathBuf;

pub mod Bare;

pub mod Cargo;

pub mod CargoEntry;

pub mod CargoFile;

pub mod Kind;

pub mod Lock;

pub mod NPM;

pub mod NPMEntry;

pub mod NPMFile;

/// One manifest the policy lets the pass see.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The absolute path of the manifest file.
	pub Path:PathBuf,

	/// The absolute directory that owns the manifest.
	pub Directory:PathBuf,

	/// The directory relative to the Land root, with forward slashes.
	pub Scope:String,

	/// Which ecosystem owns the file.
	pub Kind:Kind::Enum,

	/// Whether the file sits inside the vendored fork tree.
	pub Dependent:bool,
}
