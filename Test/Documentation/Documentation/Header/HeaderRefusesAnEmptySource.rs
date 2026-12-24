//! # Test::Documentation::Documentation::Header::HeaderRefusesAnEmptySource: HeaderRefusesAnEmptySource

use std::{
	fs,
	os::unix::fs::PermissionsExt,
	path::{Path, PathBuf},
};

use Maintain::Documentation::{Header, Scope, Tree, Verify};

#[test]
fn Fn() {
	let At = crate::Support::Scratch::Fn("documentation-empty");

	let Source = At.join("Element/Maintain/Configuration/Source/Documentation");

	fs::create_dir_all(&Source).expect("source");

	fs::write(Source.join("_headers"), "\n").expect("policy");

	assert!(Header::Fn(&At, &At).is_err());

	let _ = fs::remove_dir_all(&At);
}
