//! # ServiceGraph::Bag: the `__CEL_SERVICES__` bag graph
//!
//! ## Contract
//!
//! - `ServiceGraphBag`: `Declared` probe keys, `AccessorKeys` populated keys, `Readers`
//!   key -> shell files, `Exposed` resolved exposures, and the derived drift
//!   lists (`UndeclaredReads`, `UnpopulatedReads`, `DeclaredNotPopulated`,
//!   `UnreadAccessorKeys`, `UnusedDeclared`).
//!
//! ## Limits
//!
//! - Sets are ordered (`BBTreeSet`) so reports are deterministic.

/// The `__CEL_SERVICES__` bag graph and its findings.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ServiceGraphBag {

	pub Declared: BBTreeSet<String>,

	pub AccessorKeys: BBTreeSet<String>,

	pub Readers: BBTreeMap<String, BBTreeSet<String>>,

	pub Exposed: Vec<crate::Model::Exposed>,

	pub UndeclaredReads: Vec<String>,

	pub UnpopulatedReads: Vec<String>,

	pub DeclaredNotPopulated: Vec<String>,

	pub UnreadAccessorKeys: Vec<String>,

	pub UnusedDeclared: Vec<String>,
}

// Canonical ServiceGraphServiceGraphBag Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ServiceGraphBagKind,

	"ServiceGraphServiceGraphBag",

	ServiceGraphBag,

	Columns = [
		"Declared",

		"AccessorKeys",

		"Readers",

		"Exposed",

		"UndeclaredReads",

		"UnpopulatedReads",

		"DeclaredNotPopulated",

		"UnreadAccessorKeys",

		"UnusedDeclared"
	]
);

/// Canonical Container row for one ServiceGraphBag.
pub type ServiceGraphBagContainer = Carrier::Row<ServiceGraphBagKind>;

impl ServiceGraphBag {

	/// Wraps this ServiceGraphBag row as one canonical Container row.
	pub fn As_Container(&self) -> ServiceGraphBagContainer {
		ServiceGraphBagContainer::From_Body(
			String::from("ServiceGraphServiceGraphBag"),

			self.clone(),
		)
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
