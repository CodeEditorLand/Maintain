//! # Derive::Reverse::Extract::Row::BindingGroup: one `RouteBindings` group.
//!
//! ## Contract
//!
//! - `Struct`: one `RouteBindings` group: a reason and the authored targets it
//!   covers.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Extract::Row`; the parent module owns the
//!   shared contract.

/// One `RouteBindings` group: a reason and the authored targets it covers.
#[derive(serde::Deserialize)]
pub(crate) struct Struct {

	pub(crate) Reason:String,

	pub(crate) Routes:Vec<BindingRow>,
}

use crate::Derive::Reverse::Extract::Row::BindingRow::Struct as BindingRow;
