//! # Documentation::Render::Split: The Element trees, and the workspace tree when the pass covers it.
//!
//! ## Contract
//!
//! - `Fn`: The Element trees, and the workspace tree when the pass covers it.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Render`; the parent module owns the shared
//!   contract.

/// The Element trees, and the workspace tree when the pass covers it.
pub fn Fn(
	Targets: &[DocumentationScope],
) -> (Vec<DocumentationScope>, Option<DocumentationScope>) {
	let mut Elements: Vec<DocumentationScope> = Vec::new();

	let mut Alone: Option<DocumentationScope> = None;

	for Each in Targets {
		match Each.Name.as_str() {
			crate::Documentation::Render::Aggregate::Const => {
				Alone = Some(Each.clone())
			},

			_ => Elements.push(Each.clone()),
		}
	}

	(Elements, Alone)
}

use ::DocumentationCore::Scope::DocumentationScope;
