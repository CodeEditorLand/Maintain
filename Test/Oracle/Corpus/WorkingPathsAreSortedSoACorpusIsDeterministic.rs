//! # Test::Oracle::Corpus::WorkingPathsAreSortedSoACorpusIsDeterministic: assert source paths are returned in sorted order regardless of filesystem traversal order

/// Assert source paths are returned in sorted order regardless of filesystem
/// traversal order.
#[test]
fn WorkingPathsAreSortedSoACorpusIsDeterministic() {
	let Root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("Oracle-Sorted");

	match std::fs::remove_dir_all(&Root) {
		Ok(_) => {},

		Err(_) => {},
	}

	std::fs::create_dir_all(&Root).expect("fixture root");

	for Each in ["c.ts", "a.ts", "b.ts"] {
		std::fs::write(
			Root.join(Each),
			"export interface X { run(): void; }\n",
		)
		.expect(Each);
	}

	let Holder = Oracle::Origin::Working::OriginWorking {
		Label: "sorted".to_string(),

		Root: Root.clone(),
	};

	// Traversal order is not a canonical identity: the paths must not depend on
	// the order the filesystem happens to return them in.
	let Paths = Oracle::Origin::Source::OriginSourceTrait::Paths(&Holder)
		.expect("paths");

	assert_eq!(
		Paths,
		vec!["a.ts".to_string(), "b.ts".to_string(), "c.ts".to_string()]
	);
}

use std::path::Path;

use Oracle;
