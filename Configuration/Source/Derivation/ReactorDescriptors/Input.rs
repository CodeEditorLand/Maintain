//! # Derivation::ReactorDescriptors::Input: one Reactor descriptor data type
//!
//! ## Contract
//!
//! - `Struct`: the former `ReactorDescriptors::Input` struct and its impl verbatim.
//!
//! ## Limits
//!
//! - Data/type leaf only.

/// Input of the Reactor descriptor derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The Land root.
	pub Root: PathBuf,
}

impl Struct {
	/// Construct the input for a repository root.
	pub fn New(Root: PathBuf) -> Self { Struct { Root } }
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
