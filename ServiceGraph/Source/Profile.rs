//! # ServiceGraph::Profile: per-profile reachability input
//!
//! ## Contract
//!
//! - `ServiceGraphProfile`: `ReachableSides` (for example `browser`, `node`, `both`),
//!   `DisabledModules`, and `IncludeUnknown`. `Default` is an empty selection.
//!
//! ## Limits
//!
//! - The caller supplies the profile selection; this module does not read the
//!   build profile/feature matrix itself.

/// Per-profile reachability selection.
#[derive(Debug, Clone, Default)]
pub struct ServiceGraphProfile {

	pub ReachableSides: Vec<String>,

	pub DisabledModules: Vec<String>,

	pub IncludeUnknown: bool,
}

// Canonical ServiceGraphServiceGraphProfile Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ServiceGraphProfileKind,

	"ServiceGraphServiceGraphProfile",

	ServiceGraphProfile,

	Columns = ["ReachableSides", "DisabledModules", "IncludeUnknown"]
);

/// Canonical Container row for one ServiceGraphProfile.
pub type ServiceGraphProfileContainer = Carrier::Row<ServiceGraphProfileKind>;

impl ServiceGraphProfile {

	/// Wraps this ServiceGraphProfile row as one canonical Container row.
	pub fn As_Container(&self) -> ServiceGraphProfileContainer {
		ServiceGraphProfileContainer::From_Body(
			format!("ServiceGraphServiceGraphProfile:{}", self.IncludeUnknown),

			self.clone(),
		)
	}
}
