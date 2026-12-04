//=============================================================================//
// File Path: Element/Maintain/Source/Function/Update/Workspace.rs
//=============================================================================//
// Module: Workspace
//
// Brief Description: Report which manifests own a Cargo workspace.
//
// WHY THIS EXISTS:
// ================
//
// The cargo half of a pass runs one command per workspace, not one per
// manifest: a member crate has no lock file of its own, so `cargo update`
// from its directory either fails or edits the workspace it belongs to.
// The ownership question is answered by the file itself - a manifest that
// declares a `[workspace]` header is the root, and every manifest below it
// is a member - so no verb has to guess from a directory name or keep a
// list of roots that goes stale on the next new crate.
//
// WHAT IT REFUSES:
// ================
//
// - A path pattern: the answer comes from the text, not from where the
//   file sits, because a member may sit anywhere below its root.
// - A missing file: an unreadable manifest owns nothing, so a caller never
//   runs a command in a directory it could not read.
// - A second header list: `[workspace]` is the only spelling that makes an
//   owner, and it lives here alone.
//
// Implementation detail: `Header` is the one line this module looks for,
// and no other module may restate it.
//=============================================================================//

use std::{fs, path::Path};

/// The header that makes a manifest the owner of a workspace.
const Header:&str = "[workspace]";

/// Report whether the manifest at `At` owns a Cargo workspace.
pub fn Fn(At:&Path) -> bool {
	let Text = match fs::read_to_string(At) {
		Ok(Text) => Text,

		Err(_) => return false,
	};

	Text.lines().any(|Line| Line.trim() == Header)
}
