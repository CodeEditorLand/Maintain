//! # Update::Ecosystem: which ecosystem one run covers
//!
//! ## What this is
//!
//! The filter a run applies: whether one ecosystem is in scope, and the
//! manifests one scope covers. `Keep` is the predicate both answers rest
//! on.
//!
//! ## Why it exists
//!
//! `--Ecosystem=cargo` is the flag a maintainer reaches for when only one
//! half of the tree may move, and the answer it needs is one predicate asked
//! in two places: while a plan is built, so a filtered run never runs a
//! command it would discard, and while the scope table is printed, so the
//! list matches the run. One predicate means the two can never disagree, and
//! a filtered plan is still one pass over the same targets.
//!
//! A run with no filter covers every ecosystem, which is why the answer is a
//! question about a pair rather than a second enum with an `All` variant:
//! absence already says "all of them", and a variant would be a second way
//! to spell the same thing.
//!
//! ## What it refuses
//!
//! - A string: the ecosystems are `Manifest::Kind`, the one closed set the
//!   whole crate shares.
//! - A second list: no module keeps its own ecosystems beside this one.
//! - Behaviour: the predicate decides membership, never what a run does.
//!
//! Exports: `Fn`, the filtering query; `Keep` is its predicate.

use crate::Manifest::Kind;

pub mod Keep {

	//! # Update::Ecosystem::Keep: whether one ecosystem is in scope
	//!
	//! ## What this is
	//!
	//! One predicate over a pair: an ecosystem, and the optional filter a run
	//! was given.
	//!
	//! ## Why it exists
	//!
	//! A plan and the scope table ask the same membership question, and two
	//! spellings of it would eventually disagree. Keeping the answer in one
	//! function is what makes a filtered plan and a filtered report describe
	//! the same set of files.
	//!
	//! Absence of a filter means every ecosystem, so the answer is a question
	//! about a pair rather than a second enum with an `All` variant.
	//!
	//! ## What it refuses
	//!
	//! - A string: the ecosystems are `Manifest::Kind`, the one closed set the
	//!   crate shares.
	//! - Behaviour: the predicate decides membership, never what a run does.

	use crate::Manifest::Kind;

	/// Whether a run scoped to `Scope` includes `Each`.
	pub fn Fn(Each:Kind::Enum, Scope:Option<Kind::Enum>) -> bool {
		match Scope {
			Some(Only) => Only == Each,

			None => true,
		}
	}
}

/// The manifests one scope covers, in discovery order.
pub fn Fn(
	Targets:&[crate::Manifest::Struct],

	Scope:Option<Kind::Enum>,
) -> Vec<crate::Manifest::Struct> {
	let mut Out:Vec<crate::Manifest::Struct> = Vec::new();

	for Target in Targets {
		if Keep::Fn(Target.Kind, Scope) {
			Out.push(Target.clone());
		}
	}

	Out
}
