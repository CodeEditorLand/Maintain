//! # FeatureCore::Registry::Capability::Find: find one capability row by tier name
//!
//! ## Contract
//!
//! - `Fn`: find one capability row by its tier name.
//!
//! ## Limits
//!
//! - Pure lookup over the canonical capability table.

/// Find one capability row by its tier name.
pub fn Fn(Name: &str) -> Option<&'static CapabilityRow> {
	CAPABILITIES.iter().find(|Each| Each.Name == Name)
}

use crate::Model::CapabilityRow;

use super::Table::Const as CAPABILITIES;
