//! # Grammar::Tree::Contract::TreeDirectory::New: an empty directory node
//!
//! ## Contract
//!
//! - `Struct::New() -> Struct`: an empty directory node.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Tree::Contract::TreeDirectory`; the parent module
//!   owns the shared contract.

impl Struct {

	/// An empty directory node.
	pub(crate) fn New() -> Self {
		Self {
			Directories:std::collections::BTreeMap::new(),

			Leaves:Vec::new(),
		}
	}
}

use super::Struct;
