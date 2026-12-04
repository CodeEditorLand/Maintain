//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Plan.rs
//=============================================================================//
// Module: Plan
//
// Brief Description: Everything one update run decided, before it moves.
//
// WHY THIS EXISTS:
// ================
//
// An update pass answers three questions, and the third is the one that
// matters: what does a tool get to do, what does Land write itself, and
// what is refused, and why. A run that reports "nothing changed" because
// it silently skipped a vendored fork or an unfinished range is worse
// than a run that fails. Holding the whole decision in one value means it
// can be printed and thrown away - which is what `--dry-run` does - and
// that the answer a reader sees is the answer the pass would carry out,
// not a second rendering of it.
//
// WHAT IT REFUSES:
// ================
//
// - Behaviour: building a plan reads manifests, the lock file and the
//   policy, and that lives under `Function`; this file states the shape.
// - An unnamed refusal: an entry the pass saw and left alone is a
//   `Refusal` carrying a reason, never an absence.
// - A second mode list: `Mode` is the only place the three modes exist.
//
// Exports: `Plan`, the entry shape; its relations are the child modules.
//=============================================================================//

use crate::Interface::Policy::Mode::Mode;

/// One command or write an update run performs.
pub mod Action;

/// Which pass a plan serves.
pub mod Intent;

/// Everything a reader is owed that is not an action.
pub mod Note;

/// The record of carrying one plan out.
pub mod Outcome;

/// One entry the pass saw and did not touch, with the reason.
pub mod Refusal;

/// Everything one update run decided, in the order it decided it.
#[derive(Debug, Clone)]
pub struct Plan {
	/// Which authority the plan was built under.
	pub Mode:Mode,

	/// The one line the verb prints above the actions.
	pub Summary:String,

	/// Every command and write, in the order they run.
	pub Actions:Vec<Action::Action>,

	/// Every entry the pass saw and left alone, with the reason.
	pub Refusals:Vec<Refusal::Refusal>,

	/// Everything a reader is owed that is not an action.
	pub Notes:Vec<Note::Note>,
}
