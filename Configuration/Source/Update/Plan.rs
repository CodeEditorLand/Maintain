//! # Update::Plan: everything one update run decided, before it moves
//!
//! ## What this is
//!
//! The whole decision one update run made: the mode it was built under,
//! the one line the verb prints, and the ordered actions, refusals and
//! notes. Its relations are the child modules.
//!
//! ## Why it exists
//!
//! An update pass answers three questions, and the third is the one that
//! matters: what does a tool get to do, what does Land write itself, and
//! what is refused, and why. A run that reports "nothing changed" because
//! it silently skipped a vendored fork or an unfinished range is worse
//! than a run that fails. Holding the whole decision in one value means it
//! can be printed and thrown away - which is what `--DryRun` does - and
//! that the answer a reader sees is the answer the pass would carry out,
//! not a second rendering of it.
//!
//! ## What it refuses
//!
//! - Behaviour: building a plan reads manifests, the lock file and the policy,
//!   and that lives in `Build`; this file states the shape.
//! - An unnamed refusal: an entry the pass saw and left alone is a `Refusal`
//!   carrying a reason, never an absence.
//! - A second mode list: `Mode` is the only place the three modes exist.
//!
//! Exports: `Struct`, the entry shape; its relations are the child
//! modules.

use crate::Policy::Mode;

pub mod Action;

pub mod Build;

pub mod Intent;

pub mod Note;

pub mod Outcome;

pub mod Refusal;

/// Everything one update run decided, in the order it decided it.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Which authority the plan was built under.
	pub Mode:Mode::Enum,

	/// The one line the verb prints above the actions.
	pub Summary:String,

	/// Every command and write, in the order they run.
	pub Actions:Vec<Action::Enum>,

	/// Every entry the pass saw and left alone, with the reason.
	pub Refusals:Vec<Refusal::Struct>,

	/// Everything a reader is owed that is not an action.
	pub Notes:Vec<Note::Struct>,
}
