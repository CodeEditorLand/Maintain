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

impl ContractTreeDirectory {
	/// An empty directory node.
	pub(crate) fn New() -> Self {
		Self { Directories: BBTreeMap::new(), Leaves: Vec::new() }
	}
}

use bbtree::unsync::BBTreeMap;

use super::ContractTreeDirectory;
