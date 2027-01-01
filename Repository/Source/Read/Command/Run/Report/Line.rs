//! # Repository::Read::Command::Run::Report::Line: one repository and the message its verb returned
//!
//! ## Contract
//!
//! - `Fn(Out:&mut String, Target:&Repository::RepositoryRepository,
//!   Message:&str)`: append `<Path>\t<Message>\n` to `Out`.
//! - `MUST NOT` fail: the write target is a `String` (mechanism: `writeln!`
//!   into a `String`, result discarded).
//!
//! ## Limits
//!
//! - Does not escape or reject a `Message` containing a tab or newline; the
//!   verb's message is expected to be one line.
//!
//! Because: every repository operation except `Status` reports one line, and
//! one separator keeps the tab the report standard fixes in one place.

/// Render one line for one repository and the message its verb returned.
pub fn Fn(
	Out: &mut String,

	Target: &crate::RepositoryRepository,

	Message: &str,
) {
	let _ = writeln!(Out, "{}\t{}", Target.Path.display(), Message);
}

use std::fmt::Write as _;
