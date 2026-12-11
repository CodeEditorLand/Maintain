//! # Report::Phase: the word a dry run and a write share
//!
//! ## What this is
//!
//! The one choice between the plan's wording and the write's wording:
//! `would configure` in a dry run, `configured` in a write.
//!
//! ## Why it exists
//!
//! Every verb that honours `--DryRun` printed the same two-arm match, and
//! thirty copies of it were thirty chances for one verb to say `would` in a
//! write or the past tense in a plan. One function means the distinction is
//! made once.
//!
//! ## What it refuses
//!
//! - A third state: a verb either planned or wrote; there is no other arm.
//! - A formatted word: both spellings are static, so a caller cannot build
//!   a sentence the report grammar does not know.
//!
//! Implementation detail: `Fn` is the only function here.

/// The plan's word, or the write's word.
pub fn Fn(DryRun:bool, Would:&'static str, Did:&'static str) -> &'static str {
	match DryRun {
		true => Would,

		false => Did,
	}
}
