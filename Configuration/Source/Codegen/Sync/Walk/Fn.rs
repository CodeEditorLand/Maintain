//! # Codegen::Sync::Walk::Fn: every source file under one root
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Vec<PathBuf>`: walk `Root` through the one crate walker
//!   (`Runtime::Walk::Fn::Fn`), skipping build and generated directory names,
//!   and return the file paths in slash-normalised order.
//! - `MUST` use `Runtime::Walk::Fn::Fn`, never a second walker (mechanism:
//!   single call).
//! - `MUST` keep `Runtime::Walk::Skip::Build::Fn` and
//!   `Runtime::Walk::Skip::Generated::Fn` as the skip rule (mechanism: `Keep`).
//! - `MUST` sort by slash-normalised path text so walk order does not depend on
//!   the host separator (mechanism: `sort_by_key`).
//!
//! ## Limits
//!
//! - Does not filter by language; the caller applies
//!   `Eliminate::Contract::Language::Of::Fn` or an extension check.

/// Every file under `Root`, never entering a build or vendor directory.
pub fn Fn(Root:&Path) -> Vec<PathBuf> {

	let mut Paths = crate::Runtime::Walk::Fn::Fn(
		Root,

		|Entry:&Entry| {
			match Entry.Name.to_str() {
				Some(Name) => super::Keep::Fn(Name),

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

use crate::Runtime::Walk::Entry::Struct as Entry;
