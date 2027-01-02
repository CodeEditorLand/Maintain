//! # Test::Watch::Normalize::NormalizeAndBatchFilterIgnoredAndGeneratedPaths: normalize and batch filter ignored, generated and out-of-root paths and deduplicate sorted batches.

/// Normalize and batch filter ignored, generated and out-of-root paths and deduplicate sorted batches.
#[test]
fn NormalizeAndBatchFilterIgnoredAndGeneratedPaths() {
	let Root = Path::new("D:/Land");

	assert_eq!(
		Normalize(Root, Path::new("D:\\Land\\Element\\A.rs")),
		Some(String::from("Element/A.rs"))
	);

	assert_eq!(Normalize(Root, Path::new("D:/Other/A.rs")), None);

	assert_eq!(Normalize(Root, Path::new("Element/../A.rs")), None);

	assert!(Skipped("Target/Knowledge.redb"));

	assert!(Skipped("Element/Common/TypeScript/Generated/Table.ts"));

	assert!(Skipped(".git/HEAD"));

	let Batch = Batch::From_Paths(
		Root,
		&[
			String::from("Element/B.rs"),
			String::from("Element/B.rs"),
			String::from("Element/A.rs"),
			String::from("Target/Knowledge.redb"),
		],
	);

	assert_eq!(
		Batch.Paths,
		vec![String::from("Element/A.rs"), String::from("Element/B.rs")]
	);

	assert_eq!(Batch.Offered, 4);

	assert_eq!(Batch.Dropped, 1);
}

use std::path::Path;

use LibraryMaintain::Build::Watch::{Batch::Struct as Batch, Normalize::Fn as Normalize, Skipped::Fn as Skipped};
