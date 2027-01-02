//! # FeatureCore::Registry::Tier::Table: tier/flag to Cargo feature mapping rows
//!
//! ## Contract
//!
//! - `Const`: only flags whose implementation is feature-gated are mapped; the
//!   truthy `MistDNS` flag is handled by `Feature_Of::Fn`.
//!
//! ## Limits
//!
//! - Plain data table; the barrel `Registry::Tier` declares this module.

/// The tier/flag to Cargo feature mapping. Only flags whose implementation is
/// feature-gated are mapped; the truthy `MistDNS` flag is handled by
/// `Feature_Of::Fn` exactly like the previous table.
pub const Const: &[TierFeatureRow] = &[TierFeatureRow {
	Key: "TierWebSocket",

	Value: "Mist",

	Feature: "MistWebSocket",
}];

use super::TierFeatureRow::Struct::Struct as TierFeatureRow;
