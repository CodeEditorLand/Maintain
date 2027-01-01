//! # ServiceGraph::Graph: the workbench dependency-injection graph
//!
//! ## Contract
//!
//! - `ServiceGraphGraphRow`: services and consumers from the Rest facts, import/refined maps
//!   per module, statically resolved registrations indexed by service id, and
//!   unresolved/dynamic registration rows.
//!
//! ## Limits
//!
//! - `ByModule` / `BySymbol` hold cloned service rows for direct lookup; the
//!   canonical list remains `Services`.

/// The workbench DI graph.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ServiceGraphGraphRow {

	pub Root: std::path::PathBuf,

	pub VsRoot: std::path::PathBuf,

	pub Services: Vec<crate::Model::Service>,

	pub Consumers: Vec<crate::Model::Consumer>,

	pub ByModule: BBTreeMap<String, Vec<crate::Model::Service>>,

	pub BySymbol: BBTreeMap<String, Vec<crate::Model::Service>>,

	pub ImportsByModule:
		BBTreeMap<String, BBTreeMap<String, crate::Model::ImportBinding>>,

	pub RefinedByModule: BBTreeMap<String, BBTreeMap<String, String>>,

	pub Registrations: Vec<crate::Model::Registration>,

	pub RegistrantsByID: BBTreeMap<String, Vec<crate::Model::Registration>>,

	pub Unresolved: Vec<crate::Model::Unresolved>,

	pub Dynamic: Vec<crate::Model::Dynamic>,
}

// Canonical ServiceGraphServiceGraphGraphRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ServiceGraphGraphRowKind,

	"ServiceGraphServiceGraphGraphRow",

	ServiceGraphGraphRow,

	Columns = [
		"Root",

		"VsRoot",

		"Services",

		"Consumers",

		"ByModule",

		"BySymbol",

		"ImportsByModule",

		"RefinedByModule",

		"Registrations",

		"RegistrantsByID",

		"Unresolved",

		"Dynamic"
	]
);

/// Canonical Container row for one ServiceGraphGraphRow.
pub type ServiceGraphGraphRowContainer = Carrier::Row<ServiceGraphGraphRowKind>;

impl ServiceGraphGraphRow {

	/// Wraps this ServiceGraphGraphRow row as one canonical Container row.
	pub fn As_Container(&self) -> ServiceGraphGraphRowContainer {
		ServiceGraphGraphRowContainer::From_Body(
			String::from("ServiceGraphServiceGraphGraphRow"),

			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;
