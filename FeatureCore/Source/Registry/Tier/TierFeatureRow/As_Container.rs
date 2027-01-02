//! # FeatureCore::Registry::Tier::TierFeatureRow::As_Container: wrap one row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: returns the canonical `FeatureCoreTierFeatureRow` Container row
//!   carrying this row's identity key.
//!
//! ## Limits
//!
//! - One leaf of `Registry::Tier::TierFeatureRow`; the parent owns the row contract.

impl super::Struct::Struct {
	/// Wraps this TierFeatureRow row as one canonical Container row.
	pub fn As_Container(&self) -> TierFeatureRowContainer {
		TierFeatureRowContainer::From_Body(
			format!("FeatureCoreTierFeatureRow:{}", self.Key),
			self.clone(),
		)
	}
}

use super::Type::Type as TierFeatureRowContainer;
