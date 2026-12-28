//! # Derive::Reverse::Extract::Row::LegacyGroup: one `LegacyAliasGroups` entry.
//!
//! ## Contract
//!
//! - `Struct`: one `LegacyAliasGroups` entry.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Extract::Row`; the parent module owns the
//!   shared contract.

/// One `LegacyAliasGroups` entry.
#[derive(serde::Deserialize)]
pub(crate) struct Struct {

	pub(crate) Methods:Vec<String>,

	pub(crate) Reason:String,
}
