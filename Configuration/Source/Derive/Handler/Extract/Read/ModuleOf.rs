//! # Derive::Handler::Extract::Read::ModuleOf: The `::`-joined module path of a file under the ARRT handler tree.
//!
//! ## Contract
//!
//! - `Fn`: The `::`-joined module path of a file under the ARRT handler tree.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Handler::Extract::Read`; the parent module owns the
//!   shared contract.

/// The `::`-joined module path of a file under the ARRT handler tree.
pub(crate) fn Fn(Path:&str) -> Option<String> {

	let Rest = Path.split_once(Tree)?.1;

	let Stem = Rest.strip_suffix(".rs").unwrap_or(Rest);

	if Stem.is_empty() || Stem.split('/').any(str::is_empty) {
		return None;
	}

	Some(Stem.split('/').collect::<Vec<&str>>().join("::"))
}

use crate::Derive::Handler::Extract::Contract::Tree::Const as Tree;
