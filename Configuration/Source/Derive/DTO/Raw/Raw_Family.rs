//! # Derive::DTO::Raw::Raw_Family: One parsed family before type resolution.
//!
//! ## Contract
//!
//! - `Struct`: One parsed family before type resolution.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed family before type resolution.
#[derive(Debug, Clone)]
pub(crate) struct Struct {

	pub(crate) Name:String,

	pub(crate) Outputs:Outputs,

	pub(crate) Items:Vec<Raw_Item>,

	pub(crate) Imports:BBTreeMap<String, BBTreeMap<String, Vec<String>>>,
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use crate::Derive::DTO::{
	Manifest::Outputs::Struct as Outputs,
	Raw::Raw_Item::Struct as Raw_Item,
};
