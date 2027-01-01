//! # ServiceGraph::DisabledImpactEntry: a service left without registrant by disabled modules
//!
//! ## Contract
//!
//! - `ServiceGraphDisabledImpactEntry`: `service`, the disabled `registrants`, and the outside
//!   `consumersOutside` that would remain.
//!
//! ## Limits
//!
//! - Advisory impact row; not a build instruction.

/// One disabled-module impact row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ServiceGraphDisabledImpactEntry {

	pub service: String,

	pub registrants: Vec<String>,

	pub consumersOutside: Vec<String>,
}

/// Validates one ServiceGraphDisabledImpactEntry row: service is required.
pub fn Validate_ServiceGraphDisabledImpactEntry(
	Body: &ServiceGraphDisabledImpactEntry,
) -> Result<(), String> {

	if Body.service.trim().is_empty() {
		return Err(String::from(
			"ServiceGraphServiceGraphDisabledImpactEntry: service is required",
		));
	}

	Ok(())
}

// Canonical ServiceGraphServiceGraphDisabledImpactEntry Container kind (`Body
// = Struct`).
Carrier::Define_Container_Kind!(
	ServiceGraphDisabledImpactEntryKind,

	"ServiceGraphServiceGraphDisabledImpactEntry",

	ServiceGraphDisabledImpactEntry,

	Columns = ["service", "registrants", "consumersOutside"],

	Validate = Validate_ServiceGraphDisabledImpactEntry
);

/// Canonical Container row for one ServiceGraphDisabledImpactEntry.
pub type ServiceGraphDisabledImpactEntryContainer =
	Carrier::Row<ServiceGraphDisabledImpactEntryKind>;

impl ServiceGraphDisabledImpactEntry {

	/// Wraps this ServiceGraphDisabledImpactEntry row as one canonical
	/// Container row.
	pub fn As_Container(&self) -> ServiceGraphDisabledImpactEntryContainer {
		ServiceGraphDisabledImpactEntryContainer::From_Body(
			format!(
				"ServiceGraphServiceGraphDisabledImpactEntry:{}",

				self.service
			),

			self.clone(),
		)
	}
}
