//! # Derivation::ReactorDescriptors::Row: one Reactor descriptor data type
//!
//! ## Contract
//!
//! - `Struct`: the former `ReactorDescriptors::Row` struct verbatim.
//!
//! ## Limits
//!
//! - Data/type leaf only.

/// One derived descriptor row: the metadata the Mountain compile-time
/// expansion must produce for one authored `Rows::ROWS` row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Derived wire method string (`channel.AsStr()`).
	pub Wire: String,

	/// Common channel variant name.
	pub Channel: String,

	/// Derived scheduler lane (`channel.Priority()`).
	pub Lane: String,

	/// Authored capability id, checked against the naming policy.
	pub Capability: String,

	/// Authored handler or router target.
	pub Target: String,

	/// Fixed result encoding (`JSON`).
	pub Result: String,

	/// Authored human-readable result layout.
	pub Result_Layout: String,

	/// Fixed cancellation policy (`None`).
	pub Cancel: String,

	/// Fixed feature gate (`ReactorCommands` or `ReactorDomainCommands`).
	pub Feature_Gate: String,

	/// Fixed fallback policy (`Legacy`).
	pub Fallback: String,

	/// Authored runtime context name.
	pub Context: String,

	/// Authored routing contract name.
	pub Contract: String,

	/// Authored argument specs.
	pub Args: Vec<Argument>,
}


use super::Argument::Struct as Argument;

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
