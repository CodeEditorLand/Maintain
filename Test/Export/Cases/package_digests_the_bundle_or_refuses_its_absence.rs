//! # Test::Export::Cases::package_digests_the_bundle_or_refuses_its_absence: Assert `package` refuses an absent bundle by path, digests a present one, and digests the portable executable of a `--no-bundle` build.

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

/// Assert `package` digests the portable executable a `--no-bundle` build
/// produces, and still requires the installer bundle when bundling was not
/// skipped.
#[test]
fn No_Bundle() {

	let Root = std::env::temp_dir().join(format!(
		"maintain-export-package-no-bundle-{}",

		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	let Binary = Root
		.join(format!("Target/debug/Mountain{}", std::env::consts::EXE_SUFFIX));

	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Root = Root.clone();

	Fixture.BuildArgs = vec![String::from("--no-bundle")];

	let Handler = Handler_For("package").expect("package handler");

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the portable app is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("portable app absent"),

		"the refusal names the absence, got: {Cause}"
	);

	assert!(
		Cause.contains(&Binary.display().to_string()),

		"the refusal names the path, got: {Cause}"
	);

	std::fs::create_dir_all(Binary.parent().expect("binary parent"))
		.expect("creates the target directory");

	std::fs::write(&Binary, b"binary").expect("writes the portable binary");

	let Outcome = Handler(&Fixture).expect("digests the portable app");

	assert_eq!(Outcome.Digest.len(), 64);

	assert!(
		Outcome.Digest.chars().all(|Char| Char.is_ascii_hexdigit()),

		"package digest `{}` is hex",

		Outcome.Digest
	);

	assert_eq!(Outcome.Command, "Publish::Digest");

	assert_eq!(Outcome.Gate, "portable app present (--no-bundle)");

	// A normal build that did not skip bundling still requires the installer
	// directory even though the portable executable exists.
	Fixture.BuildArgs.clear();

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the bundle is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("bundle absent"),

		"the normal build still requires the bundle, got: {Cause}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;
