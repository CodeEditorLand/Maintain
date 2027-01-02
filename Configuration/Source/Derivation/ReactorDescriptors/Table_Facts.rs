//! # Derivation::ReactorDescriptors::Table_Facts: one Reactor descriptor data type
//!
//! ## Contract
//!
//! - `Struct`: the former `ReactorDescriptors::Table_Facts` struct verbatim.
//!
//! ## Limits
//!
//! - Data/type leaf only.

/// Canonical facts parsed once and shared by both table derivations.
pub(super) struct Struct<'a> {
	pub(super) Channel_Wires: &'a BBTreeMap<String, String>,

	pub(super) Lanes: &'a BBTreeMap<String, String>,

	pub(super) Default_Lane: &'a str,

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
