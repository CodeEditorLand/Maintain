//! # DeriveReverse::Reverse::Extract::Row::KeyGroup: one `RouteKeyGroups` entry.
//!
//! ## Contract
//!
//! - `Struct`: one `RouteKeyGroups` entry: a reason and the keys it allowlists.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract::Row`; the parent module owns the
//!   shared contract.

/// One `RouteKeyGroups` entry: a reason and the keys it allowlists.
#[derive(serde::Deserialize)]
pub struct Struct {
	pub Reason:String,

	pub Keys:Vec<String>,
}
