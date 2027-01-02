//! # Manual::Render::Table: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Table` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Header: &[&str], Rows: Vec<Vec<String>>) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	Out.push(format!("| {} |", Header.join(" | ")));

	Out.push(format!("| {} |", vec!["---"; Header.len()].join(" | ")));

	for Row in Rows {
		Out.push(format!("| {} |", Row.join(" | ")));
	}

	Out.push(String::new());

	Out
}
