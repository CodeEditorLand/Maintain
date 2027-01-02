//! # Test::Validate::Naming::Fcd::fcd_scan_flags_authored_legacy_paths_and_ignores_generated_or_validator_owned_ones: FCD scan flags authored legacy paths and ignores generated or validator owned ones.

/// FCD scan flags authored legacy paths and ignores generated or validator owned ones.
#[test]
fn fcd_scan_flags_authored_legacy_paths_and_ignores_generated_or_validator_owned_ones()

 {

	let Fixture = TestSupport::Scratch::Dir::Fn("land-validate", "fcd");

	let Cleanup = || {
		let _ = std::fs::remove_dir_all(&Fixture);
	};

	Cleanup();

	let Write = |Relative:&str, Content:&str| {
		let Path = Fixture.join(Relative);

		std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

		std::fs::write(&Path, Content).expect("write");
	};

	Write("Element/Example/Source/Legacy.rs", "const Root:&str = \".fcd\";");

	Write(
		"Element/Example/Source/Current.rs",

		"const Root:&str = \".fiddee\";",
	);

	Write(
		"Element/Example/Source/Unrelated.ts",

		"const MIME = \".fcdt\"; const Hex = \"0x1.fcd9eep+38f\";",
	);

	Write("Documentation/GitHub/Guide.md", "Legacy data lives in ~/.fcd.");

	Write("Model/Changes.md", "Old path: ~/.fcd/cache");

	Write("README.md", "Old path: ~/.fcd");

	Write(
		"Element/Maintain/Documentation/Rust/Validate.md",

		"Guard mentions .fcd",
	);

	Write(
		"Element/Maintain/Configuration/Source/Validate/Check/Shared_Framework.rs",

		"const Forbidden = \".fcd\";",
	);

	Write("Element/Maintain/Test/Validate.rs", "const Forbidden = \".fcd\";");

	Write("Documentation/Rust/doc/generated.html", "<p>~/.fcd</p>");

	Write("Element/Example/Target/Generated.rs", "const Old = \".fcd\";");

	let Found = Check::Shared_Framework::Fcd_Hits(&Fixture);

	Cleanup();

	assert_eq!(
		Found,

		vec![
			String::from("Documentation/GitHub/Guide.md:1"),

			String::from("Element/Example/Source/Legacy.rs:1"),

			String::from("Model/Changes.md:1"),

			String::from("README.md:1"),
		]
	);
}

use LibraryMaintain::Validate::Check;
