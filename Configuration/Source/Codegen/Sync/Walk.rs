//! # Codegen::Sync::Walk: every source file under one root
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Vec<PathBuf>`: walk `Root` through the one crate walker
//!   (`Runtime::Walk::Fn`), skipping build and generated directory names, and
//!   return the file paths in slash-normalised order.
//! - `MUST` use `Runtime::Walk::Fn`, never a second walker (mechanism: single
//!   call).
//! - `MUST` keep `Runtime::Walk::Skip::Build` and
//!   `Runtime::Walk::Skip::Generated` as the skip rule (mechanism: `Keep`).
//! - `MUST` sort by slash-normalised path text so walk order does not depend on
//!   the host separator (mechanism: `sort_by_key`).
//!
//! ## Limits
//!
//! - Does not filter by language; the caller applies `Eliminate::Language::Of`
//!   or an extension check.
//!
//! Because: every scan in `Sync` must see the same file set, so the skip rule
//! lives in one helper.

use std::path::{Path, PathBuf};

use crate::Runtime::Walk::Entry::Struct as Entry;

/// Every file under `Root`, never entering a build or vendor directory.
pub fn Fn(Root:&Path) -> Vec<PathBuf> {

	let mut Paths = crate::Runtime::Walk::Fn(
		Root,

		|Entry:&Entry| {
			match Entry.Name.to_str() {
				Some(Name) => Keep(Name),

				None => true,
			}
		},

		|Entry:&Entry| Entry.File,
	)
	.Paths;

	Paths.sort_by_key(|At| Spatial::Path::Slash(&At.to_string_lossy()));

	Paths
}

/// Whether the walk may enter one directory name.
fn Keep(Name:&str) -> bool {

	!crate::Runtime::Walk::Skip::Build(Name)

		&& !crate::Runtime::Walk::Skip::Generated(Name)
}
