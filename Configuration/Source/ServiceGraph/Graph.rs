//! # ServiceGraph::Graph: the workbench dependency-injection graph
//!
//! ## Contract
//!
//! - `Struct`: services and consumers from the Rest facts, import/refined maps
//!   per module, statically resolved registrations indexed by service id, and
//!   unresolved/dynamic registration rows.
//!
//! ## Limits
//!
//! - `ByModule` / `BySymbol` hold cloned service rows for direct lookup; the
//!   canonical list remains `Services`.

/// The workbench DI graph.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Struct {

	pub Root:std::path::PathBuf,

	pub VsRoot:std::path::PathBuf,

	pub Services:Vec<crate::ServiceGraph::Model::Service>,

	pub Consumers:Vec<crate::ServiceGraph::Model::Consumer>,

	pub ByModule: std::collections::BTreeMap<
		String,

		Vec<crate::ServiceGraph::Model::Service>,

	>,

	pub BySymbol: std::collections::BTreeMap<
		String,

		Vec<crate::ServiceGraph::Model::Service>,

	>,

	pub ImportsByModule: std::collections::BTreeMap<
		String,

		std::collections::BTreeMap<
			String,

			crate::ServiceGraph::Model::ImportBinding,

		>,

	>,

	pub RefinedByModule: std::collections::BTreeMap<
		String,

		std::collections::BTreeMap<String, String>,

	>,

	pub Registrations:Vec<crate::ServiceGraph::Model::Registration>,

	pub RegistrantsByID: std::collections::BTreeMap<
		String,

		Vec<crate::ServiceGraph::Model::Registration>,

	>,

	pub Unresolved:Vec<crate::ServiceGraph::Model::Unresolved>,

	pub Dynamic:Vec<crate::ServiceGraph::Model::Dynamic>,
}
