//! # Update::Workspace: does a manifest own a Cargo workspace
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> bool`: true when a line of the manifest at `At`, trimmed,
//!   equals `[workspace]`.
//! - `MUST` answer from the file text, never from the path or directory name
//!   (mechanism: reads `At` and scans its lines).
//! - `MUST` treat a missing or unreadable manifest as owning nothing
//!   (mechanism: `Take_Ok_Or(..., return false)`).
//! - `MUST NOT` recognise any other header spelling (mechanism: exact
//!   comparison against `Header`).
//!
//! ## Limits
//!
//! - Does not parse TOML; a header inside a comment or string that trims to
//!   `[workspace]` would match, and `[workspace.dependencies]` does not.
//! - Does not walk the tree or decide membership; only answers for one file.
//!
//! Implementation detail: `Header` is used by `Fn` alone, and no other
//! module may restate it.

use std::{fs, path::Path};

/// The header that makes a manifest the owner of a workspace.
const Header:&str = "[workspace]";

/// Report whether the manifest at `At` owns a Cargo workspace.
pub fn Fn(At:&Path) -> bool {

	let Text = M!(Take_Ok_Or(fs::read_to_string(At), Text, _, return false));

	Text.lines().any(|Line| Line.trim() == Header)
}
