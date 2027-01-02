//! # Build::Package::Tests::Schema::Parses_Checksum_Lines_And_Rejects_Traversal: checksum parsing accepts sorted sums and rejects traversal paths

/// Checksum parsing accepts sorted sums and rejects traversal paths.
#[test]
fn Parses_Checksum_Lines_And_Rejects_Traversal() {
	let Hash = "A".repeat(64);

	let Text = format!("{Hash}  BUILD.json\n{Hash}  app/a.txt\n");

	let Parsed = Checksum::Parse(&Text);

	assert!(Parsed.Sorted);

	assert_eq!(Parsed.Rows.len(), 2);

	assert_eq!(Parsed.Malformed_Count, 0);

	assert_eq!(Parsed.Duplicate_Count, 0);

	let Bad =
		format!("{Hash}  ../escape.txt\n{Hash} app/one-space.txt\nshort\n");

	let Parsed = Checksum::Parse(&Bad);

	assert_eq!(Parsed.Rows.len(), 0);

	assert_eq!(Parsed.Malformed_Count, 3);

	let Duplicate = format!("{Hash}  BUILD.json\n{Hash}  BUILD.json\n");

	let Parsed = Checksum::Parse(&Duplicate);

	assert_eq!(Parsed.Rows.len(), 1);

	assert_eq!(Parsed.Duplicate_Count, 1);

	let Unsorted = format!("{Hash}  app/b.txt\n{Hash}  app/a.txt\n");

	let Parsed = Checksum::Parse(&Unsorted);

	assert_eq!(Parsed.Rows.len(), 2);

	assert!(!Parsed.Sorted);
}

use crate::Build::Package::Checksum;
