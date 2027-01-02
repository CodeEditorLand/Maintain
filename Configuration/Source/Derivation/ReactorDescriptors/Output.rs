//! # Derivation::ReactorDescriptors::Output: one Reactor descriptor data type
//!
//! ## Contract
//!
//! - `Struct`: the former `ReactorDescriptors::Output` struct verbatim.
//!
//! ## Limits
//!
//! - Data/type leaf only.

/// Typed output of the Reactor descriptor derivation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Derived file table first, then the derived domain table.
	pub Tables: Vec<Table>,

	/// One check row per table invariant; `Level` is `pass` or `error`.
	pub Checks: Vec<::Generator::Validate::CheckRow>,

	/// Every error row's message, in check order.
	pub Problems: Vec<String>,
}


use super::Table::Struct as Table;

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
