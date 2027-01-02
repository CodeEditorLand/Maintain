//! # Test::Oracle::Corpus::TreeSkipsFailedModulesAndOnlyCountsNonSourceFiles: assert `Tree` skips a module that fails to parse and counts non-source files without listing them as skipped

/// Assert `Tree` skips a module that fails to parse and counts non-source
/// files without listing them as skipped.
#[test]
fn TreeSkipsFailedModulesAndOnlyCountsNonSourceFiles() {
	let Root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("Oracle-Tree");

	match std::fs::remove_dir_all(&Root) {
		Ok(_) => {},

		Err(_) => {},
	}

	std::fs::create_dir_all(&Root).expect("fixture root");

	std::fs::write(
		Root.join("good.ts"),
		"export interface Good { run(): void; }\n",
	)
	.expect("good module");

	std::fs::write(Root.join("broken.ts"), "const = ;\n")
		.expect("broken module");

	std::fs::write(Root.join("view.vue"), "<template></template>\n")
		.expect("unsupported module");

	let Corpus =
		Oracle::Scan::Tree::Fn(&Oracle::Origin::Working::OriginWorking {
			Label: "0123456789012345678901234567890123456789".to_string(),

			Root: Root.clone(),
		});

	assert_eq!(Corpus.Modules.len(), 1);

	assert_eq!(Corpus.Modules[0].Path, "good.ts");

	assert_eq!(Corpus.Declarations(), 1);

	assert_eq!(Corpus.Proxies(), 0);

	// A module that failed to parse is a skip; a file that is not source at all
	// is only counted, so the skip list keeps meaning "these could not be
	// read".
	assert_eq!(Corpus.Skipped.len(), 1);

	assert_eq!(Corpus.Skipped[0].Path, "broken.ts");

	assert!(!Corpus.Skipped[0].Reason.is_empty());

	assert_eq!(Corpus.Ignored.get("vue"), Some(&1));
}

use std::path::Path;

use Oracle;
