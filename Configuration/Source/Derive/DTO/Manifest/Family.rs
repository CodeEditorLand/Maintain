//! # Derive::DTO::Manifest::Family: One Common DTO family in `DTO.json`.
//!
//! ## Contract
//!
//! - `Struct`: One Common DTO family in `DTO.json`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// One Common DTO family in `DTO.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct Struct {

	/// Struct module name (`Workspace`, `LanguageFeature`, ...).
	pub Name:String,

	/// The family's DTO declaration file, repo-relative.
	pub Source:String,

	/// DTO data types relative to `Struct::DTO`.
	pub Structs:Vec<String>,

	/// Planned generated outputs for Sky and Mountain.
	pub Outputs:Outputs,
}

use serde::Deserialize;

use crate::Derive::DTO::Manifest::Outputs::Struct as Outputs;
