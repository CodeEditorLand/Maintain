//! # FeatureCore::Registry::Tier::TierFeatureRow::Kind: canonical Container kind for one mapping row
//!
//! ## Contract
//!
//! - `Kind`: the `FeatureCoreTierFeatureRow` Container kind with `Key`, `Value`, `Feature`
//!   columns and the sibling `Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro-generated marker; the parent owns the row contract.

// Canonical FeatureCoreTierFeatureRow Container kind (`Body = TierFeatureRow`).
Carrier::Define_Container_Kind!(
	Kind,
	"FeatureCoreTierFeatureRow",
	super::Struct::Struct,
	Columns = ["Key", "Value", "Feature"],
	Validate = super::Validate::Fn
);
