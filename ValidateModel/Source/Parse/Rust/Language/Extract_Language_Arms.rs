//! # ValidateModel::Parse::Rust::Language::Extract_Language_Arms: leaf

/// Extract the `"language:*"` match-arm values of `Route.rs` in
/// first-appearance order.
pub fn Fn(Source: &str) -> Result<Vec<String>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("Route.rs: {Error}"))?;

	let mut Visitor =
		Language_Arms_Visitor { Arms: Vec::new(), Seen: BBTreeSet::new() };

	syn::visit::Visit::visit_file(&mut Visitor, &File);

	Ok(Visitor.Arms)
}

use bbtree::unsync::{BBTreeSet};

use crate::Parse::Rust::Language::Language_Arms_Visitor::Struct as Language_Arms_Visitor;
