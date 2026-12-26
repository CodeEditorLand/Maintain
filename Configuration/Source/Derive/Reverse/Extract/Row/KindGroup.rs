//! # Derive::Reverse::Extract::Row::KindGroup: one `RouteKindOverrides` group.
//!
//! ## Contract
//!
//! - `Struct`: one `RouteKindOverrides` group: a reason and the authored kinds
//!   it covers.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Extract::Row`; the parent module owns the
//!   shared contract.

/// One `RouteKindOverrides` group: a reason and the authored kinds it covers.
#[derive(serde::Deserialize)]
pub(crate) struct Struct {

	pub(crate) Reason:String,

	pub(crate) Routes:Vec<KindRow>,
}

use crate::Derive::Reverse::Extract::Row::KindRow::Struct as KindRow;
