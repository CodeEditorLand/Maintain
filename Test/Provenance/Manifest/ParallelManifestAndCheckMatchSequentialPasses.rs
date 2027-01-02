//! # Test::Provenance::Manifest::ParallelManifestAndCheckMatchSequentialPasses: parallel manifest builds and provenance checks match sequential passes byte for byte.

/// Parallel manifest builds and provenance checks match sequential passes byte for byte.
#[test]
fn ParallelManifestAndCheckMatchSequentialPasses() {
	// Negative control for the parallel entry hashing and per-row finding
	// checks: concurrent manifest builds and provenance checks over one scratch
	// tree must produce the exact same manifest bytes and finding rows as a
	// sequential pass, including non-empty stale-input findings.
	let Root = Scratch("parallel-determinism");

	let Ledger = Ledger(&Root);

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	Provenance::Manifest::Write(&Root, &Manifest).expect("write manifest");

	Write(&Root.join("Element/Test/Input.txt"), "input-v2\n");

	let Sequential_Text = Provenance::Manifest::JSON(
		&Provenance::Manifest::Build_From(&Root, &Ledger)
			.expect("sequential manifest"),
	)
	.expect("manifest text");

	let Sequential_Findings =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("sequential check");

	assert!(
		Sequential_Findings
			.iter()
			.any(|Each| Each.Kind == Provenance::Check::Kind::StaleInput),
		"the scratch tree produces stale-input findings"
	);

	let Concurrent: Vec<(String, Vec<Provenance::Check::Finding>)> =
		std::thread::scope(|Scope| {
			let Handles: Vec<_> = (0..4)
				.map(|_| {
					Scope.spawn(|| {
						let Manifest =
							Provenance::Manifest::Build_From(&Root, &Ledger)
								.expect("concurrent manifest");

						let Text = Provenance::Manifest::JSON(&Manifest)
							.expect("concurrent manifest text");

						let Findings =
							Provenance::Check::Fn_From(&Root, &Ledger)
								.expect("concurrent check");

						(Text, Findings)
					})
				})
				.collect();

			Handles
				.into_iter()
				.map(|Handle| Handle.join().expect("parallel worker"))
				.collect()
		});

	for (Text, Findings) in Concurrent {
		assert_eq!(
			Text, Sequential_Text,
			"concurrent manifest bytes equal the sequential pass"
		);

		assert_eq!(
			Findings, Sequential_Findings,
			"concurrent findings equal the sequential pass"
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;

use crate::Support::Ledger::Ledger::Fn as Ledger;
use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Ledger::Write::Fn as Write;
