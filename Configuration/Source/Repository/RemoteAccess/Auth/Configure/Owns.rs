//! # Repository::RemoteAccess::Auth::Configure::Owns: whether a canonical URL is one of ours
//!
//! ## Contract
//!
//! - `Fn(URL) -> bool`: true when `URL` starts with `ssh://git@github.com/` and
//!   its owner segment ends with `CodeEditorLand`.
//! - `MUST NOT` match a non-canonical URL or a vendored owner (mechanism:
//!   `strip_prefix` and the suffix test).
//!
//! ## Limits
//!
//! - Does not normalise the URL; the caller passes a canonical one.
//! - Does not verify that the repository exists.
//!
//! Because: the owner is the only fact that separates a fork of ours from a
//! vendored upstream such as `rollup/rollup` or `tc39/test262`.

/// Whether a canonical URL points at one of our own organisations.
pub fn Fn(URL:&str) -> bool {

	let Body = M!(Take_Some_Or(
		URL.strip_prefix("ssh://git@github.com/"),

		Found,

		return false
	));

	let Owner = Body.split('/').next().unwrap_or("");

	// Every organisation of ours is spelled `<Something>CodeEditorLand`:
	// `CodeEditorLand`, `DependencyCodeEditorLand`,
	// `DocumentationCodeEditorLand`. A vendored upstream (`rollup`,
	// `tc39`) never matches.
	Owner.ends_with("CodeEditorLand")
}
