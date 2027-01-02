//! # Test::Provenance::Manifest::ParallelManifestAndCheckMatchSequentialPasses: parallel manifest builds and provenance checks match sequential passes byte for byte.

/// Parallel manifest builds and provenance checks match sequential passes byte for byte.
#[test]
fn ParallelManifestAndCheckMatchSequentialPasses() {
	// Negative control for the parallel entry hashing and per-row finding
	// checks: concurrent manifest builds and provenance checks over one scratch
	// tree must produce the exact same manifest bytes and finding rows as a
	// sequential pass, including non-empty stale-input findings.
	let Root = Scratch("parallel-determinism");

	let mut Ledger = Ledger(&Root);

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Test Producer",
		"1.0.0",
		"Test.Domain",
		"cargo run -q -p Maintain -- Test",
	);

	let Key = Hosted::Derivation::Key::Of(&[b"provenance-parallel-check"]);

	let mut Certificate = Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Certificate.Inputs = vec![Hosted::Certificate::DigestRow::From_File(
		&Root,
		"Element/Test/Input.txt",
	)
	.expect("input row")];

	Certificate.Outputs = vec![Hosted::Certificate::DigestRow::From_File(
		&Root,
		"Element/Test/Output.rs",
	)
	.expect("output row")
	.With_Policy("CheckedIn")];

	Write(
		&Root.join("Element/Test/Certificate.json"),
		&Hosted::Provenance::Emit::JSON(&Certificate).expect("certificate"),
	);

	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].Certificate =
			String::from("Element/Test/Certificate.json");

		Ledger.Generators[0].CertificatePolicy = String::from("Canonical");

		Ledger.Generators[0].Outputs = vec![
			String::from("Element/Test/Output.rs"),
			String::from("Element/Test/Certificate.json"),
		];
	});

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
use crate::Support::Ledger::Rewrite_Ledger::Fn as Rewrite_Ledger;
use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Ledger::Write::Fn as Write;
