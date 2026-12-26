//! # Derive::Reverse::Extract::Row::BindingRow: one `RouteBindings` route row.
//!
//! ## Contract
//!
//! - `Struct`: one `RouteBindings` route row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Extract::Row`; the parent module owns the
//!   shared contract.

/// One `RouteBindings` route row.
#[derive(serde::Deserialize)]
pub(crate) struct Struct {

	pub(crate) Key:String,

	pub(crate) Shape:String,

	pub(crate) Proxy:String,
}
