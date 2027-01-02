//! # Manual::Render::Code_Block_Owned: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Code_Block_Owned` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Lines: Vec<String>) -> Vec<String> {
	let mut Out: Vec<String> = vec![String::from("```sh")];

	Out.extend(Lines);

	Out.push(String::from("```"));

	Out.push(String::new());

	Out
}
