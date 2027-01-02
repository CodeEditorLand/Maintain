//! # FeatureCore::Registry::Tier::TierFeatureRow::Type: canonical Container row type
//!
//! ## Contract
//!
//! - `Type`: the `Carrier::Row` of the `FeatureCoreTierFeatureRow` Container kind.
//!
//! ## Limits
//!
//! - Alias only; the parent owns the row contract.

/// Canonical Container row for one TierFeatureRow.
pub type Type = Carrier::Row<Kind>;

use super::Kind::Kind;
