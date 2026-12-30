//! # DeriveReverse::Reverse::Extract::Row::BindingRow: one `RouteBindings` route row.
//!
//! ## Contract
//!
//! - `Struct`: one `RouteBindings` route row.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract::Row`; the parent module owns the
//!   shared contract.

/// One `RouteBindings` route row.
#[derive(serde::Deserialize)]
pub struct Struct {
	pub Key:String,

	pub Shape:String,

	pub Proxy:String,
}
