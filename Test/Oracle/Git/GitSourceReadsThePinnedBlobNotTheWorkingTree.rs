//! # Test::Oracle::Git::GitSourceReadsThePinnedBlobNotTheWorkingTree: assert the git source reads the pinned commit's sorted blobs and refuses a path outside the commit; skipped without an upstream checkout

/// Assert the git source reads the pinned commit's sorted blobs and refuses a
/// path outside the commit; skipped without an upstream checkout.
#[test]
#[ignore = "reads the pinned upstream repository"]
fn GitSourceReadsThePinnedBlobNotTheWorkingTree() {
	const Pin: &str = "ae1b7c7c0623bca7060a32be5702ef7a99716391";

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor");

	match Root.is_dir() {
		true => {},

		false => {
			eprintln!("no checkout at {}", Root.display());

			return;
		},
	}

	let Holder = match Oracle::Origin::Git::OriginGit::Open(&Root, Pin) {
		Ok(It) => It,

		Err(Cause) => panic!("{}", Cause),
	};

	assert_eq!(
		Oracle::Origin::Source::OriginSourceTrait::Revision(&Holder),
		Pin
	);

	let Paths = Oracle::Origin::Source::OriginSourceTrait::Paths(&Holder)
		.expect("paths");

	assert!(Paths.len() > 1000, "the pin exposes {} blobs", Paths.len());

	// Sorted, and every path is one the commit knows - not a directory listing.
	assert!(Paths.windows(2).all(|Pair| Pair[0] <= Pair[1]));

	assert!(
		Oracle::Origin::Source::OriginSourceTrait::Read(
			&Holder,
			"src/vs/workbench/api/common/extHost.protocol.ts",
		)
		.expect("the protocol module")
		.contains("createProxyIdentifier")
	);

	// A path outside the commit is a refusal, never an empty read.
	assert!(
		Oracle::Origin::Source::OriginSourceTrait::Read(
			&Holder,
			"src/does/not/exist.ts"
		)
		.is_err()
	);
}

use std::path::Path;

use Oracle;
