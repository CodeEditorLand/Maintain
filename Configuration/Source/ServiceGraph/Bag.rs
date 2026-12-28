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
//! - Sets are ordered (`BTreeSet`) so reports are deterministic.

/// The `__CEL_SERVICES__` bag graph and its findings.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Struct {

	pub Declared:std::collections::BTreeSet<String>,

	pub AccessorKeys:std::collections::BTreeSet<String>,

	pub Readers:
		std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,

	pub Exposed:Vec<crate::ServiceGraph::Model::Exposed>,

	pub UndeclaredReads:Vec<String>,

	pub UnpopulatedReads:Vec<String>,

	pub DeclaredNotPopulated:Vec<String>,

	pub UnreadAccessorKeys:Vec<String>,

	pub UnusedDeclared:Vec<String>,
}
