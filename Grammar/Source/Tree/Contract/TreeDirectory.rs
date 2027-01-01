//! # Grammar::Tree::Contract::TreeDirectory: one derived directory in a `ModuleTree!`
//!
//! ## Contract
//!
//! - `ContractTreeDirectory`: child directories, sorted by module name, and
//!   leaf files in this directory.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Tree::Contract`; the parent module owns the shared
//!   contract.

pub(crate) mod New;

/// One derived directory in a `ModuleTree!` expansion.
pub(crate) struct ContractTreeDirectory {
	/// Child directories, sorted by module name.
	pub(crate) Directories: BBTreeMap<String, ContractTreeDirectory>,

	/// Leaf files in this directory: `(module name, file name)`.
	pub(crate) Leaves: Vec<(String, String)>,
}

use bbtree::unsync::BBTreeMap;
