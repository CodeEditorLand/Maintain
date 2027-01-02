//! # Format::Context::Dispatch: which pass owns one file, from its extension
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Option<Kind::FormatKindEnum>`: the pass that owns the
//!   file's extension, matched case-insensitively, or `None` when no row claims
//!   it.
//! - `MUST` map each extension to exactly one `Kind::FormatKindEnum` through
//!   the `Owned::Const` table (mechanism: one `(extension, pass)` row per
//!   extension). `Owned::Markdown_Extensions` is the one Markdown-extension
//!   owner: the Prettier rows read it here and `Kind::Pass::Rows` reads it for
//!   the native Markdown table pass's `Beside` pairing.
//! - `MUST NOT` open the file; the decision reads the extension only
//!   (mechanism: `Path::extension`).
//!
//! ## Limits
//!
//! - Does not decide whether the file is text, generated or excluded; those are
//!   `Generated`, `Tree` and each pass's own fence.
//! - Has no row for `Dos2Unix`; `Tree` adds the line-ending rule to every
//!   target beside whichever formatter owns it.
//! - Does not fall back to a default pass for an unclaimed extension.
//!
//! Implementation detail: `Owned::Const` is the table used by `Fn`, and
//! `Owned::Markdown_Extensions` is shared with `Kind::Pass::Rows`.

pub(crate) mod Owned;

/// The pass that owns `At`, or none when no formatter claims it.
pub fn Fn(At: &Path) -> Option<Kind::FormatKindEnum> {
	let Extension = {
		let Extension = At.extension()?;

		Extension.to_str()?.to_ascii_lowercase()
	};

	for (Name, Pass) in crate::Context::Dispatch::Owned::Const {
		if Name == Extension {
			return Some(Pass);
		}
	}

	None
}

use std::path::Path;

use crate::Kind;
