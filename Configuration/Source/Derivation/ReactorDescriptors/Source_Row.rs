//! # Derivation::ReactorDescriptors::Source_Row: one Reactor descriptor data type
//!
//! ## Contract
//!
//! - `Struct`: the former `ReactorDescriptors::Source_Row` struct verbatim.
//!
//! ## Limits
//!
//! - Data/type leaf only.

/// One authored row parsed from `Rows.rs`.
pub(super) struct Struct {
	pub(super) Channel: String,

	pub(super) Args: Vec<Source_Argument>,

	pub(super) Result_Layout: String,

	pub(super) Target: String,

	pub(super) Capability: String,

	pub(super) Context: Option<String>,

	pub(super) Contract: Option<String>,
}


use super::Source_Argument::Struct as Source_Argument;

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
