//! # DeriveReverse::Reverse::Extract::Row::KindRow: one `RouteKindOverrides` route row.
//!
//! ## Contract
//!
//! - `Struct`: one `RouteKindOverrides` route row.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract::Row`; the parent module owns the
//!   shared contract.

/// One `RouteKindOverrides` route row.
#[derive(serde::Deserialize)]
pub struct Struct {
	pub Key:String,

	pub Kinds:Vec<String>,
}
