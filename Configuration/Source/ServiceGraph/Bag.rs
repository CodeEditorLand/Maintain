//! # ServiceGraph::Bag: the `__CEL_SERVICES__` bag graph
//!
//! ## Contract
//!
//! - `Struct`: `Declared` probe keys, `AccessorKeys` populated keys, `Readers`
//!   key -> shell files, `Exposed` resolved exposures, and the derived drift
//!   lists (`UndeclaredReads`, `UnpopulatedReads`, `DeclaredNotPopulated`,
//!   `UnreadAccessorKeys`, `UnusedDeclared`).
//!
//! ## Limits
//!
//! - Sets are ordered (`BBTreeSet`) so reports are deterministic.

/// The `__CEL_SERVICES__` bag graph and its findings.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	pub Declared:BBTreeSet<String>,

	pub AccessorKeys:BBTreeSet<String>,

	pub Readers:BBTreeMap<String, BBTreeSet<String>>,

	pub Exposed:Vec<crate::ServiceGraph::Model::Exposed>,

	pub UndeclaredReads:Vec<String>,

	pub UnpopulatedReads:Vec<String>,

	pub DeclaredNotPopulated:Vec<String>,

	pub UnreadAccessorKeys:Vec<String>,

	pub UnusedDeclared:Vec<String>,
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
