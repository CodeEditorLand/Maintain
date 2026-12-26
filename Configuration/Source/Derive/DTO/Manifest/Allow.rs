//! # Derive::DTO::Manifest::Allow: One Mountain-internal serde type that stays authored.
//!
//! ## Contract
//!
//! - `Struct`: One Mountain-internal serde type that stays authored.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// One Mountain-internal serde type that stays authored.
#[derive(Debug, Clone, Deserialize)]
pub struct Struct {

	/// Mountain source path, repo-relative.
	pub Path:String,

	/// The serde-derived Rust item name.
	pub Struct:String,

	/// Why the type is not a wire DTO.
	pub Reason:String,
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use serde::Deserialize;
