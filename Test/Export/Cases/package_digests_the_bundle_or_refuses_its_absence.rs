//! # Test::Export::Cases::package_digests_the_bundle_or_refuses_its_absence: Assert `package` refuses an absent bundle by path and digests a present one.

/// Assert `package` refuses an absent bundle by path and digests a present
/// one.
#[test]
fn Fn() {

	let Root = std::env::temp_dir()
		.join(format!("maintain-export-package-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	// The package hook resolves the host's bundle layout (`.app` on macOS, an
	// installer directory on Windows and Linux); the fixture follows it.
	let Relative = match std::env::consts::OS {
		"macos" => "bundle/macos/Mountain.app",

		"windows" => "bundle/nsis",

		_ => "bundle/deb",
	};

	let Bundle = Root.join(format!("Element/Mountain/Target/debug/{Relative}"));

	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Root = Root.clone();

	let Handler = Handler_For("package").expect("package handler");

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the bundle is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("bundle absent"),

		"the refusal names the absence, got: {Cause}"
	);

	assert!(
		Cause.contains(&Bundle.display().to_string()),

		"the refusal names the path, got: {Cause}"
	);

	std::fs::create_dir_all(&Bundle).expect("creates the bundle directory");

	std::fs::write(Bundle.join("Mountain"), b"binary")
		.expect("writes the bundle binary");

	let Outcome = Handler(&Fixture).expect("digests the present bundle");

	assert_eq!(Outcome.Digest.len(), 64);

	assert!(
		Outcome.Digest.chars().all(|Char| Char.is_ascii_hexdigit()),

		"package digest `{}` is hex",

		Outcome.Digest
	);

	assert_eq!(Outcome.Command, "Publish::Digest");

	assert_eq!(Outcome.Gate, "bundle present");

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;
