//! # DeriveReverse::Reverse::Extract::Row::LegacyGroup: one `LegacyAliasGroups` entry.
//!
//! ## Contract
//!
//! - `Struct`: one `LegacyAliasGroups` entry.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract::Row`; the parent module owns the
//!   shared contract.

/// One `LegacyAliasGroups` entry.
#[derive(serde::Deserialize)]
pub struct Struct {
	pub Methods:Vec<String>,

	pub Reason:String,
}
