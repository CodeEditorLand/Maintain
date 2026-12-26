//! # Derive::Relay::Source::Routes::Fn: Read every string literal inside the `Routes` static initialiser.
//!
//! ## Contract
//!
//! - `Fn`: Read every string literal inside the `Routes` static initialiser.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source::Routes`; the parent module owns the
//!   shared contract.

/// Read every string literal inside the `Routes` static initialiser.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse or no `Routes` static exists.
pub fn Fn(Text:&str, Path:&str) -> Result<BTreeSet<String>, Vec<String>> {

	let File = syn::parse_file(Text)
		.map_err(|Cause| vec![format!("{Path}: {Cause}")])?;

	for Item in &File.items {
		let syn::Item::Static(Static) = Item else {
			continue;
		};

		if Static.ident != "Routes" {
			continue;
		}

		let mut Visitor = Literals(BTreeSet::new());

		Visitor.visit_expr(&Static.expr);

		return Ok(Visitor.0);
	}

	Err(vec![format!("{Path}: no `Routes` static")])
}

use std::collections::BTreeSet;

use syn::visit::{self, Visit};

use crate::Derive::Relay::Source::Routes::Literals::Struct as Literals;
