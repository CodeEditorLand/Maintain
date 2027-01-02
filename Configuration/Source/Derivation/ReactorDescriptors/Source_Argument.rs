//! # Derivation::ReactorDescriptors::Source_Argument: one Reactor descriptor data type
//!
//! ## Contract
//!
//! - `Struct`: the former `ReactorDescriptors::Source_Argument` struct verbatim.
//!
//! ## Limits
//!
//! - Data/type leaf only.

/// One authored argument parsed from `Rows.rs`.
pub(super) struct Struct {
	pub(super) Name: String,

	pub(super) Source: String,

	pub(super) Kind: String,

	pub(super) Required: bool,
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
