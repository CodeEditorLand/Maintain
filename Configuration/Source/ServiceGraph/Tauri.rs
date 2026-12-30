//! # ServiceGraph::Tauri: Mountain's Tauri managed-state graph
//!
//! ## Contract
//!
//! - `Struct`: `Consumers` managed type -> consuming files, `Providers` with
//!   derived types, `MissingProviders`, `UnresolvedProviders` and
//!   `ManagedWithoutConsumers`.
//!
//! ## Limits
//!
//! - Types are canonical source names, not resolved Rust types.

/// The Tauri managed-state graph.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	pub Consumers:BBTreeMap<String, BBTreeSet<String>>,

	pub Providers:Vec<crate::ServiceGraph::Model::TauriProvider>,

	pub MissingProviders:Vec<crate::ServiceGraph::Model::MissingProvider>,

	pub UnresolvedProviders:Vec<crate::ServiceGraph::Model::TauriProvider>,

	pub ManagedWithoutConsumers:Vec<String>,
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
