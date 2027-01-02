//! # FeatureCore::Registry::Tier::TierFeatureRow::Validate: validate one mapping row
//!
//! ## Contract
//!
//! - `Fn`: validate one `TierFeatureRow`: Key is required.
//!
//! ## Limits
//!
//! - One leaf of `Registry::Tier::TierFeatureRow`; the parent owns the row contract.

/// Validates one TierFeatureRow row: Key is required.
pub fn Fn(Body: &TierFeatureRow) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from("FeatureCoreTierFeatureRow: Key is required"));
	}

	Ok(())
}

use super::Struct::Struct as TierFeatureRow;
