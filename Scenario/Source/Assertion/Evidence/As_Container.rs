//! # Scenario::Assertion::Evidence::As_Container: wrap one Evidence row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl Evidence` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of `Evidence`.

impl super::Struct::Struct {
	/// Wraps this Evidence row as one canonical Container row.
	pub fn As_Container(&self) -> EvidenceContainer {
		EvidenceContainer::From_Body(
			format!("ScenarioEvidence:{}", self.ID),
			self.clone(),
		)
	}
}


use super::Type::Type as EvidenceContainer;
