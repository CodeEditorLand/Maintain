//! # ServiceGraph::Tauri: Mountain's Tauri managed-state graph
//!
//! ## Contract
//!
//! - `ServiceGraphTauri`: `Consumers` managed type -> consuming files, `Providers` with
//!   derived types, `MissingProviders`, `UnresolvedProviders` and
//!   `ManagedWithoutConsumers`.
//!
//! ## Limits
//!
//! - Types are canonical source names, not resolved Rust types.

/// The Tauri managed-state graph.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ServiceGraphTauri {

	pub Consumers: BBTreeMap<String, BBTreeSet<String>>,

	pub Providers: Vec<crate::Model::TauriProvider>,

	pub MissingProviders: Vec<crate::Model::MissingProvider>,

	pub UnresolvedProviders: Vec<crate::Model::TauriProvider>,

	pub ManagedWithoutConsumers: Vec<String>,
}

// Canonical ServiceGraphServiceGraphTauri Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ServiceGraphTauriKind,

	"ServiceGraphServiceGraphTauri",

	ServiceGraphTauri,

	Columns = [
		"Consumers",

		"Providers",

		"MissingProviders",

		"UnresolvedProviders",

		"ManagedWithoutConsumers"
	]
);

/// Canonical Container row for one ServiceGraphTauri.
pub type ServiceGraphTauriContainer = Carrier::Row<ServiceGraphTauriKind>;

impl ServiceGraphTauri {

	/// Wraps this ServiceGraphTauri row as one canonical Container row.
	pub fn As_Container(&self) -> ServiceGraphTauriContainer {
		ServiceGraphTauriContainer::From_Body(
			String::from("ServiceGraphServiceGraphTauri"),

			self.clone(),
		)
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
