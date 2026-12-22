//! # Manifest: one declared dependency file and the entries it holds
//!
//! ## Contract
//!
//! - `Struct`: one manifest: absolute `Path` and `Directory`, `Scope` relative
//!   to the Land root, `Kind`, and `Dependent`.
//! - `MUST` store an absolute `Path`, a forward-slash `Scope` and a
//!   `Kind::Enum`; discovery decides `Dependent` once.
//! - Refuses a fourth ecosystem: `Kind::Enum` has exactly `Cargo`, `NPM` and
//!   `Python` (mechanism: enum type).
//! - Refuses a relative path or re-derived scope: callers read the recorded
//!   fields (mechanism: type).
//!
//! ## Limits
//!
//! - Does not validate that `Path` exists or that `Scope` matches `Directory`.
//! - Does not classify a file; discovery supplies `Kind` and `Dependent`.
//!
//! Because: the scanner, writer and report speak one type instead of raw
//! lines and parsed JSON.

use std::path::PathBuf;

pub mod Bare;

pub mod Cargo;

pub mod Kind;

pub mod Lock;

pub mod NPM;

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
