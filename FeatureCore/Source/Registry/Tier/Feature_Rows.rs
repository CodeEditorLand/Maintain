//! # FeatureCore::Registry::Tier::Feature_Rows: tier/flag mapping accessor
//!
//! ## Contract
//!
//! - `Fn`: the tier/flag to Cargo feature rows.
//!
//! ## Limits
//!
//! - Pure lookup over the canonical mapping table.

/// The tier/flag to Cargo feature rows.
pub fn Fn() -> &'static [TierFeatureRow] { super::Table::Const }

use super::TierFeatureRow::Struct::Struct as TierFeatureRow;
