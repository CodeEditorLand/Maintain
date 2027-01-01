//! # Test::Codegen::TransportManifest::Generated::Coverage_Negative: missing and extra rows are detected

/// The row-set coverage helper reports a missing row, an extra row, refuses an
/// empty expectation, and accepts an exact match.
#[test]
fn Coverage_Negative() {
	let mut Expected = bbtree::unsync::BBTreeSet::new();

	let mut Actual = bbtree::unsync::BBTreeSet::new();

	assert!(
		crate::Support::Coverage::Fn(&Expected, &Actual, "empty")
			.expect_err("empty expectation must be refused")
			.contains("empty"),
		"empty expectation is a negative control"
	);

	Expected.insert(String::from("row/a"));

	assert!(
		crate::Support::Coverage::Fn(&Expected, &Actual, "missing")
			.expect_err("missing row must be detected")
			.contains("missing"),
		"missing row is detected"
	);

	Actual.insert(String::from("row/a"));

	Actual.insert(String::from("row/b"));

	assert!(
		crate::Support::Coverage::Fn(&Expected, &Actual, "extra")
			.expect_err("extra row must be detected")
			.contains("extra"),
		"extra row is detected"
	);

	Actual.remove(&String::from("row/b"));

	crate::Support::Coverage::Fn(&Expected, &Actual, "exact")
		.expect("exact row set passes");
}
