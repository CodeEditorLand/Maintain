//! # Report::Phase: the word a dry run and a write share
//!
//! ## Contract
//!
//! - `Fn(<DryRun>, <Would>, <Did>) -> &'static str`: returns `<Would>` when
//!   `<DryRun>` is true, `<Did>` otherwise.
//! - `MUST` return one of the two static spellings the caller passed, so a verb
//!   cannot build a word the report grammar does not know.
//!
//! ## Limits
//!
//! - Does not validate `<Would>` or `<Did>`: both are caller-supplied `&'static
//!   str`.

/// The plan's word, or the write's word.
pub fn Fn(
	DryRun: bool,

	Would: &'static str,

	Did: &'static str,
) -> &'static str {
	match DryRun {
		true => Would,

		false => Did,
	}
}
