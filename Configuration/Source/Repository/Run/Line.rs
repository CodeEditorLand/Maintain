//! # Repository::Run::Line: one repository and the message its verb returned
//!
//! ## What this is
//!
//! The one-line block: the repository's work tree, a tab, and the message.
//!
//! ## Why it exists
//!
//! Every repository operation except `Status` reports one line. Keeping the
//! join here means the dispatcher cannot invent a second separator, and the
//! tab the report standard fixes lives in one place.
//!
//! ## What it refuses
//!
//! - A message with a tab or newline: the verb's message is already a single
//!   line; a caller that breaks that rule is a verb defect, not a printer
//!   decision.
//!
//! Implementation detail: `Fn` is the only function here.

use std::fmt::Write as _;

/// Render one line for one repository and the message its verb returned.
pub fn Fn(Out:&mut String, Target:&crate::Repository::Struct, Message:&str) {
	let _ = writeln!(Out, "{}\t{}", Target.Path.display(), Message);
}
