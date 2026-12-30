//! # DeriveDTO::DTO::Raw::Raw_Family: One parsed family before type resolution.
//!
//! ## Contract
//!
//! - `Struct`: One parsed family before type resolution.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed family before type resolution.
#[derive(Debug, Clone)]
pub struct Struct {
	pub Name:String,

	pub Outputs:Outputs,

	pub Items:Vec<Raw_Item>,

	pub Imports:BBTreeMap<String, BBTreeMap<String, Vec<String>>>,
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use crate::DTO::{
	Manifest::Outputs::Struct as Outputs,
	Raw::Raw_Item::Struct as Raw_Item,
};
