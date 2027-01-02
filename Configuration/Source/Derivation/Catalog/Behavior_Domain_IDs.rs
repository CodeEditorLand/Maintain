//! # Derivation::Catalog::Behavior_Domain_IDs: implemented ids and versions of every behavior adapter
//!
//! ## Contract
//!
//! - `Fn() -> Vec<(ID, Domain_ID, Version)>`: the implemented domain ids and versions of every behavior adapter, for `Registry::Drift::Validate::Fn()` drift checks.
//!
//! ## Limits
//!
//! - Derived from the behavior list; no second table.

/// The implemented domain ids and versions of every behavior adapter, for
/// `Registry::Drift::Validate::Fn()` drift checks.
pub fn Fn() -> Vec<(&'static str, &'static str, &'static str)>
{
	Behaviors()
		.into_iter()
		.map(|Each| (Each.ID, (Each.Domain_ID)(), (Each.Version)()))
		.collect()
}

use super::Behavior::List::Fn as Behaviors;
