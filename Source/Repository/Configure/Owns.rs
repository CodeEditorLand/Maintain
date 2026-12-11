//! # Repository::Configure::Owns: whether a canonical URL is one of ours
//!
//! ## What this is
//!
//! The predicate that decides whether a normalised GitHub URL belongs to an
//! organisation of this tree, so `Configure` names the remote `Source`; any
//! other owner is somebody else's repository and is named `Parent`.
//!
//! ## Why it exists
//!
//! The shell script this verb ports renamed `origin` to `Source`
//! unconditionally, which mislabels a vendored upstream (`rollup/rollup`,
//! `tc39/test262`) as ours. The owner is the only fact that separates the
//! two, and it is one suffix test.
//!
//! ## What it refuses
//!
//! - A non-canonical URL: `false`, because the caller has already normalised
//!   it and a different spelling is not a fork of ours.
//!
//! Implementation detail: `Fn` is the only function here.

/// Whether a canonical URL points at one of our own organisations.
pub fn Fn(Url:&str) -> bool {
	let Body = match Url.strip_prefix("ssh://git@github.com/") {
		Some(Found) => Found,

		None => return false,
	};

	let Owner = Body.split('/').next().unwrap_or("");

	// Every organisation of ours is spelled `<Something>CodeEditorLand`:
	// `CodeEditorLand`, `DependencyCodeEditorLand`,
	// `DocumentationCodeEditorLand`. A vendored upstream (`rollup`,
	// `tc39`) never matches.
	Owner.ends_with("CodeEditorLand")
}
