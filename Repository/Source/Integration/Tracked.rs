//! # Integration::Tracked: the remote-tracking branch a local branch tracks
//!
//! ## Contract
//!
//! - `Fn(Handle, Branch) -> Option<String>`: the remote-tracking branch a local
//!   branch tracks, when it tracks one.
//!
//! ## Limits
//!
//! - Returns `None` when the branch or its upstream cannot be resolved.

/// The remote-tracking branch a local branch tracks, when it tracks one.
pub(in crate::Integration) fn Fn(
	Handle: &git2::Repository,

	Branch: &str,
) -> Option<String> {
	let Local = Compositional::Recover! {
		Result: Handle.find_branch(Branch, git2::BranchType::Local),

		Miss: return None,
	};

	Compositional::Recover! {
		Result: Local.upstream(),

		Miss: return None,
	}
	.name()
	.ok()
	.map(str::to_string)
}
