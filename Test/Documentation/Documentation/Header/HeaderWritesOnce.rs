//! # Test::Documentation::Documentation::Header::HeaderWritesOnce: HeaderWritesOnce

use std::{
	fs,
	os::unix::fs::PermissionsExt,
	path::{Path, PathBuf},
};

use Maintain::Documentation::{Header, Scope, Tree, Verify};

#[test]
fn Fn() {
	let At = crate::Support::Scratch::Fn("documentation-header");

	let File = At.join(Tree::Path).join("doc").join("_headers");

	Header::Fn(&At, &At).expect("first write");

	let First = fs::read_to_string(&File).expect("policy");

	assert!(First.contains("frame-ancestors https://editor.land"));

	crate::Support::Mode::Fn(&File, 0o444);

	Header::Fn(&At, &At).expect("a second run writes nothing");

	assert_eq!(First, fs::read_to_string(&File).expect("policy"));

	crate::Support::Mode::Fn(&File, 0o644);

	let _ = fs::remove_dir_all(&At);
}
