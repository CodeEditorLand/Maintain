//! # Transfer::File: one file a transfer would carry
//!
//! ## Contract
//!
//! - `Struct`: one source file a transfer would carry: `Path`, `Relative` and
//!   `Same`.
//! - `MUST` record sameness from a full byte comparison of both sides, never
//!   from a timestamp or a size (mechanism: `Copy::Same`).
//!
//! ## Limits
//!
//! - Describes one file only; the caller decides whether to copy it.
//! - Does not compare the files itself; `Copy::Build` fills `Same`.
//! - Nothing at this level: declaration file; `Copy` owns walking, comparing
//!   and copying.

use std::path::PathBuf;

/// One file a transfer would carry.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The file in the source tree.
	pub Path:PathBuf,

	/// The path below the source root, which the destination mirrors.
	pub Relative:PathBuf,

	/// Whether the destination already holds these exact bytes.
	pub Same:bool,
}
