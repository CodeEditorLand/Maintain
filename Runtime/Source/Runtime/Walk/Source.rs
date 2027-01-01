//! # Runtime::Walk::Source: every source file under one root
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Vec<PathBuf>`: walk `Root` through
//!   `Runtime::Walk::Fn::Fn`, skipping build and generated directory names, and
//!   return the file paths in slash-normalised order.
//! - `MUST` keep `Runtime::Walk::Skip::Build::Fn` and
//!   `Runtime::Walk::Skip::Generated::Fn` as the one skip rule and sort by
//!   slash-normalised path text so walk order does not depend on the host
//!   separator.
//!
//! ## Limits
//!
//! - Does not filter by language; the caller applies
//!   `Eliminate::Contract::Language::Of::Fn` or an extension check.

/// Every source file under `Root`, never entering a build or generated
/// directory.
pub fn Fn(Root:&Path) -> Vec<PathBuf> {

	let mut Paths = super::Fn::Fn(
		Root,

		|Entry:&Entry| {
			match Entry.Name.to_str() {
				Some(Name) => {
					!super::Skip::Build::Fn(Name)

						&& !super::Skip::Generated::Fn(Name)
				},

				None => true,
			}
		},

		|Entry:&Entry| Entry.File,
	)
	.Paths;

	Paths.sort_by_key(|At| Spatial::Path::Slash::Fn(&At.to_string_lossy()));

	Paths
}

use std::path::{Path, PathBuf};

use super::Entry::WalkEntryRow as Entry;
