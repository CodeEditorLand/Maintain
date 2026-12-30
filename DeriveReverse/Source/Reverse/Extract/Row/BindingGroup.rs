//! # DeriveReverse::Reverse::Extract::Row::BindingGroup: one `RouteBindings` group.
//!
//! ## Contract
//!
//! - `Struct`: one `RouteBindings` group: a reason and the authored targets it
//!   covers.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract::Row`; the parent module owns the
//!   shared contract.

/// One `RouteBindings` group: a reason and the authored targets it covers.
#[derive(serde::Deserialize)]
pub struct Struct {
	pub Reason:String,

	pub Routes:Vec<BindingRow>,
}

use crate::Reverse::Extract::Row::BindingRow::Struct as BindingRow;
