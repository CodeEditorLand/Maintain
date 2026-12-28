//! # Derive::DTO::Manifest::Mapped: One Mountain wire type already mapped to a Common DTO.
//!
//! ## Contract
//!
//! - `Struct`: One Mountain wire type already mapped to a Common DTO.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// One Mountain wire type already mapped to a Common DTO.
#[derive(Debug, Clone, Deserialize)]
pub struct Struct {

	/// Mountain source path, repo-relative.
	pub Path:String,

	/// The serde-derived Rust item name.
	pub Struct:String,

	/// The Common target (`Family::DTO::Struct`).
	pub Common:String,

	/// Migration mode (`Alias` or `Adapt`).
	pub Mode:String,
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use serde::Deserialize;
