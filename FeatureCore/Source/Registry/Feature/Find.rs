//! # FeatureCore::Registry::Feature::Find: find one feature row by ID
//!
//! ## Contract
//!
//! - `Fn`: find one feature row by its ID; Cargo names shared across crates are
//!   distinguished by `Owner` through `Find_Of::Fn`.
//!
//! ## Limits
//!
//! - First match only; no owner disambiguation.

/// Find one feature row by its ID (first match; Cargo names shared across
/// crates such as `MistDNS`/`TestStage` are distinguished by `Owner` - use
/// `Find_Of::Fn` for those).
pub fn Fn(ID: &str) -> Option<&'static FeatureRow> {
	Features.iter().find(|Each| Each.ID == ID)
}

use crate::Model::FeatureRow;

use super::Table::List::Const as Features;
