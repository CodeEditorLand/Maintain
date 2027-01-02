//! # Test::Oracle::Git::AShortRevisionIsRefusedByTheGitSource: assert a short revision is refused with a message naming the full 40-character commit ID requirement

/// Assert a short revision is refused with a message naming the full
/// 40-character commit ID requirement.
#[test]
fn AShortRevisionIsRefusedByTheGitSource() {
	match Oracle::Origin::Git::OriginGit::Open(Path::new("."), "ae1b7c7c062") {
		Ok(_) => panic!("a short revision was accepted"),

		Err(Cause) => {
			assert!(Cause.contains("full 40-character commit ID"), "{}", Cause)
		},
	}
}

use std::path::Path;

use Oracle;
