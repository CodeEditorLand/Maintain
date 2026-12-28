//! # Derive::Reverse::Extract::Row::KindRow: one `RouteKindOverrides` route row.
//!
//! ## Contract
//!
//! - `Struct`: one `RouteKindOverrides` route row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Extract::Row`; the parent module owns the
//!   shared contract.

/// One `RouteKindOverrides` route row.
#[derive(serde::Deserialize)]
pub(crate) struct Struct {

	pub(crate) Key:String,

	pub(crate) Kinds:Vec<String>,
}
