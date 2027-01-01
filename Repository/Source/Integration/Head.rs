//! # Integration::Head: the branch a repository's head names
//!
//! ## Contract
//!
//! - `Fn(Handle) -> String`: the branch the repository's head names, or a word
//!   when it names none.
//!
//! ## Limits
//!
//! - Returns `unborn` or `detached` when the head names no branch.

/// The branch the repository's head names, or a word when it names none.
pub(in crate::Integration) fn Fn(Handle:&git2::Repository) -> String {

	let Reference = Compositional::Recover! {
		Result: Handle.head(),

		Miss: return "unborn".to_string(),
	};

	match Reference.shorthand() {
		Ok(Name) => Name.to_string(),

		Err(_) => "detached".to_string(),
	}
}
