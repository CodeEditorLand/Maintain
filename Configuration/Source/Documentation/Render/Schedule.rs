//! # Documentation::Render::Schedule: plan every tree, build only affected trees
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Active, Elements, Build_Tree) ->
//!   ErrorResultType<Vec<Outcome>>`: probe every Element tree in plan order,
//!   keep current trees as `Current` outcomes without scheduling them, and run
//!   only affected trees through `Step::Finish` on `Pool::Blocking::Within::Fn`
//!   bounded by `Within::Fn`.
//! - `MUST` return outcomes in the input plan order and preserve each Element's
//!   separate `Documentation/Rust` target directory (the builder owns the
//!   target directory).
//! - `MUST` skip the blocking pool entirely when no tree is affected.
//!
//! ## Limits
//!
//! - The probe pass is sequential; only the cargo-doc builds fan out.
//! - Builder failures follow the shared blocking pool's first-error rule.

/// Plan every tree and build only the affected ones.
pub fn Fn<F>(
	LandRoot: &Path,
	Active: &str,
	Elements: &[DocumentationScope],
	Build_Tree: F,
) -> ErrorResultType<Vec<crate::Documentation::Render::Outcome::Struct>>
where
	F: Fn(
			&Path,
			&DocumentationScope,
		)
			-> ErrorResultType<crate::Documentation::Render::Outcome::Struct>
		+ Clone
		+ Send
		+ Sync
		+ 'static, {
	let mut Done: Vec<Option<crate::Documentation::Render::Outcome::Struct>> =
		vec![None; Elements.len()];

	let mut Affected: Vec<(usize, DocumentationScope, Plan::Enum)> = Vec::new();

	for (Index, Target) in Elements.iter().enumerate() {
		let Input = Input::Fn(LandRoot, Target)?;

		let Decision = Step::Plan(LandRoot, Target, Active, &Input)?;

		match Decision {
			Plan::Enum::Current(Outcome) => Done[Index] = Some(Outcome),

			Affected_Decision => {
				Affected.push((Index, Target.clone(), Affected_Decision));
			},
		}
	}

	if !Affected.is_empty() {
		let Root = LandRoot.to_path_buf();

		let Built = Pool::Blocking::Within::Fn(
			Affected,
			Arc::new(move |Item: &(usize, DocumentationScope, Plan::Enum)| {
				let (Index, Target, Decision) = Item;

				let Outcome = Step::Finish(
					&Root,
					Target,
					(*Decision).clone(),
					Build_Tree.clone(),
				)?;

				Ok((*Index, Outcome))
			}),
			crate::Documentation::Render::Within::Fn(),
		)?;

		for (Index, Outcome) in Built {
			Done[Index] = Some(Outcome);
		}
	}

	let mut Out: Vec<crate::Documentation::Render::Outcome::Struct> =
		Vec::with_capacity(Done.len());

	for Each in Done {
		Out.push(Each.expect("documentation tree outcome"));
	}

	Ok(Out)
}

use std::{path::Path, sync::Arc};

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Pool;
use ::DocumentationCore::Scope::DocumentationScope;

use crate::Documentation::Render::{Input, Plan, Step};
