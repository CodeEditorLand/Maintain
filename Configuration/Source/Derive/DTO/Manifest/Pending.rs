//! # Derive::DTO::Manifest::Pending: One Mountain wire type still waiting for a Common DTO.
//!
//! ## Contract
//!
//! - `Struct`: One Mountain wire type still waiting for a Common DTO.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// One Mountain wire type still waiting for a Common DTO.
#[derive(Debug, Clone, Deserialize)]
pub struct Struct {

	/// Mountain source path, repo-relative.
	pub Path:String,

	/// The serde-derived Rust item name.
	pub Struct:String,

	/// The Common DTO family the shape belongs to.
	pub Family:String,

	/// The missing Common shape.
	pub Missing:String,

	/// The Common owner that will add the shape.
	pub Owner:String,
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use serde::Deserialize;

use crate::Derive::DTO::Manifest::Family::Struct as Family;
