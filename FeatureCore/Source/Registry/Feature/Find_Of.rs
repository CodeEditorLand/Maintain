//! # FeatureCore::Registry::Feature::Find_Of: find one feature row by owner and ID
//!
//! ## Contract
//!
//! - `Fn`: find one feature row by its owning crate and ID (the globally unique
//!   `Owner::ID` key).
//!
//! ## Limits
//!
//! - Pure lookup over the canonical feature table.

/// Find one feature row by its owning crate and ID (the globally unique
/// `Owner::ID` key).
pub fn Fn(Owner: &str, ID: &str) -> Option<&'static FeatureRow> {
	Features.iter().find(|Each| Each.Owner == Owner && Each.ID == ID)
}

use crate::Model::FeatureRow;

use super::Table::List::Const as Features;
