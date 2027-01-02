//! # FeatureCore::Registry::Tier::TierFeatureRow::Struct: one tier/flag to Cargo feature mapping row
//!
//! ## Contract
//!
//! - `Struct`: one row of the tier/flag to Cargo feature mapping.
//!
//! ## Limits
//!
//! - Plain data row; the parent owns the row contract.

/// One row of the tier/flag to Cargo feature mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Resolved-environment key (`TierWebSocket`).
	pub Key: &'static str,

	/// Resolved-environment value that selects the feature (`Mist`).
	pub Value: &'static str,

	/// Cargo feature selected (`MistWebSocket`).
	pub Feature: &'static str,
}
