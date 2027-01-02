//! # Test::Oracle::Evidence::EvidenceSpanSlicesTheDeclaredBytes: assert member evidence spans the exact declared bytes and carries distinct source and span digests

/// Assert member evidence spans the exact declared bytes and carries distinct
/// source and span digests.
#[test]
fn EvidenceSpanSlicesTheDeclaredBytes() {
	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	let Evidence = &crate::Support::Member::Fn(
		crate::Support::Named::Fn(&Report, "HoverShape"),
		"$provideHover",
	)
	.Evidence;

	let Bytes = &crate::Config::Fixture::Const
		[Evidence.StartByte as usize..Evidence.EndByte as usize];

	assert!(Bytes.starts_with("$provideHover("));

	assert!(Bytes.contains(
		"token: CancellationToken): Promise<HoverWithId | undefined>"
	));

	// The span begins where the declaration begins, by byte.
	assert_eq!(
		Evidence.StartByte as usize,
		crate::Config::Fixture::Const
			.find("$provideHover")
			.expect("the fixture declares it")
	);

	assert_eq!(Evidence.SourceSHA256, Report.SourceSHA256);

	assert_ne!(Evidence.SpanSHA256, Evidence.SourceSHA256);

	assert_eq!(Evidence.SpanSHA256.len(), 64);
}

use Oracle;
