//! # CodegenTier::Output::Tier::Table::Capabilities: compatibility adapter over the unified core
//!
//! ## Contract
//!
//! - `All()`: the declared tier capabilities as the tier mirror's `Struct`
//!   rows, derived from the one canonical owner
//!   `FeatureCore::Registry::Capability::Capabilities::Fn()`. This module no longer keeps a
//!   second capability table; it only projects the core into the
//!   `Name`/`Values`/`Default` shape the TypeScript tier renderer consumes.
//!
//! ## Limits
//!
//! - Ordering, defaults and allowed values are owned by
//!   `FeatureCore::Registry`; add or change a capability there, never here.

use super::Capability::TableCapability;

/// The declared capabilities, in registry order, as the tier mirror's rows.
pub fn All() -> Vec<TableCapability> {
	::FeatureCore::Registry::Capability::Capabilities::Fn()
		.iter()
		.map(|Row| {
			TableCapability {
				Default: Row.Default,
				Name: Row.Name,
				Values: Row.Values,
			}
		})
		.collect()
}
