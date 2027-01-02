//! # Manual::Render::Code_Block: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Code_Block` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Lines: &[&str]) -> Vec<String> {
	let mut Out: Vec<String> = vec![String::from("```sh")];

	Out.extend(Lines.iter().map(|Each| (*Each).to_string()));

	Out.push(String::from("```"));

	Out.push(String::new());

	Out
}
