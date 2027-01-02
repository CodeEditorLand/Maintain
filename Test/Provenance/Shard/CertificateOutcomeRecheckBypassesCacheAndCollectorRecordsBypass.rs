//! # Test::Provenance::Shard::CertificateOutcomeRecheckBypassesCacheAndCollectorRecordsBypass: the recheck environment bypass records rechecks without hits or misses while the next normal run misses, records and then hits.

/// The recheck environment bypass records rechecks without hits or misses while the next normal run misses, records and then hits.
#[test]
fn CertificateOutcomeRecheckBypassesCacheAndCollectorRecordsBypass() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("certificate-recheck-collector");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",
		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	LibraryMaintain::Performance::Metrics::Certificate::Clear();

	std::fs::write(Root.join("Input.txt"), "one\n").expect("write input");

	let Row = Hosted::Certificate::DigestRow::From_File(&Root, "Input.txt")
		.expect("input row");

	let Fresh = Verified_Certificate(vec![Row]);

	let Text = Hosted::Certificate::JSON(&Fresh).expect("render certificate");

	std::fs::write(Root.join("Cert.json"), &Text).expect("write certificate");

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain Test",
		"test/1",
		"Maintain.Test",
		"Maintain Test",
	);

	let Check = || {
		LibraryMaintain::Validate::Certificate::Verify_Certificate_With(
			&Root,
			"Cert.json",
			&Fresh,
			&Generator,
			|_: &Hosted::Certificate::DigestRow,

			 _: &Path|
			 -> Option<Result<(String, u64), String>> { None },
		)
	};

	{
		let _Recheck =
			Environment::Set::Fn("LAND_CERTIFICATE_OUTCOME_RECHECK", Some("1"));

		assert!(Check().is_empty());
	}

	let Recheck =
		LibraryMaintain::Performance::Metrics::Certificate::Snapshot()
			.expect("recheck collector");

	assert_eq!(
		(Recheck.Hits, Recheck.Misses, Recheck.Rechecks, Recheck.Recorded),
		(0, 0, 1, 0)
	);

	let Recheck_JSON =
		LibraryMaintain::Validate::Certificate::Outcomes_JSON(&Root);

	assert_eq!(Recheck_JSON["outcomes"].as_array().map(Vec::len), Some(0));

	assert_eq!(Recheck_JSON["collector"]["Rechecks"], 1);

	assert!(Check().is_empty());

	let Miss = LibraryMaintain::Performance::Metrics::Certificate::Snapshot()
		.expect("miss collector");

	assert_eq!(
		(Miss.Hits, Miss.Misses, Miss.Rechecks, Miss.Recorded),
		(0, 1, 1, 1)
	);

	assert!(Check().is_empty());

	let Hit = LibraryMaintain::Performance::Metrics::Certificate::Snapshot()
		.expect("hit collector");

	assert_eq!(
		(Hit.Hits, Hit.Misses, Hit.Rechecks, Hit.Recorded),
		(1, 1, 1, 1)
	);

	let Outcomes = LibraryMaintain::Validate::Certificate::Outcomes_JSON(&Root);

	assert_eq!(Outcomes["outcomes"].as_array().map(Vec::len), Some(1));

	assert_eq!(Outcomes["outcomes"][0]["passed"], true);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::Path;

use TestSupport::Environment;

use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Shard::Verified_Certificate::Fn as Verified_Certificate;
