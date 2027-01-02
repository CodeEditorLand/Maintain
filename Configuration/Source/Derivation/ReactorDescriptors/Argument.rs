//! # Derivation::ReactorDescriptors::Argument: one Reactor descriptor data type
//!
//! ## Contract
//!
//! - `Struct`: the former `ReactorDescriptors::Argument` struct verbatim.
//!
//! ## Limits
//!
//! - Data/type leaf only.

/// One derived argument row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Human-facing argument name.
	pub Name: String,

	/// Canonical source spelling (`Positional(0)`, `Named("x")` or
	/// `Field { index:1, key:"recursive" }`).
	pub Source: String,

	/// Declared argument kind (`Path`, `String`, `JSON`, `Bool`, `Number`,
	/// `Content`).
	pub Kind: String,

	/// Whether a missing argument is an error.
	pub Required: bool,
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};
