//! # Derivation::ReactorDescriptors::Table: one Reactor descriptor data type
//!
//! ## Contract
//!
//! - `Struct`: the former `ReactorDescriptors::Table` struct verbatim.
//!
//! ## Limits
//!
//! - Data/type leaf only.

/// One derived descriptor table.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Table name (`ReactorCommands` or `ReactorDomainCommands`).
	pub Name: String,

	/// Number of derived rows.
	pub Row_Count: usize,

	/// Derived rows in authored order.
	pub Rows: Vec<Row>,
}


use super::Row::Struct as Row;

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
