//! # Fixture::Environment::Cosmetic::Command_Collector::Looks: Whether an id looks like a dotted command id with no spaces.
//!
//! ## Contract
//!
//! - `Method`: Whether an id looks like a dotted command id with no spaces.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Cosmetic::Command_Collector`; the
//!   parent module owns the shared contract.

impl<'a> CosmeticCommand_Collector<'a> {
	/// Whether an id looks like a dotted command id with no spaces.
	pub(super) fn Looks(&self, ID: &str) -> bool {
		ID.contains('.') && !ID.contains(' ')
	}
}

use super::CosmeticCommand_Collector;
