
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
//! function is what makes a filtered plan and a filtered report describe the
//! same set of files.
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
