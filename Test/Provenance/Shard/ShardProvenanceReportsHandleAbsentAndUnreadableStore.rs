//! # Test::Provenance::Shard::ShardProvenanceReportsHandleAbsentAndUnreadableStore: absent stores project empty roots and outcomes while unreadable stores fail snapshots and add the additive error key.

/// Absent stores project empty roots and outcomes while unreadable stores fail snapshots and add the additive error key.
#[test]
fn ShardProvenanceReportsHandleAbsentAndUnreadableStore() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("shard-provenance-report-edges");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",
		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	LibraryMaintain::Performance::Metrics::Certificate::Clear();

	assert!(Provenance::Shard::Roots(&Root).expect("absent roots").is_empty());

	assert!(
		Provenance::Shard::Root_All(&Root).expect("absent root all").is_empty()
	);

	assert_eq!(
		Provenance::Shard::Snapshot(&Root).expect("absent snapshot"),
		(Vec::<(String, String)>::new(), String::new())
	);

	let Roots_JSON = Provenance::Shard::Roots_JSON(&Root);

	assert_eq!(Roots_JSON["shards"].as_array().map(Vec::len), Some(0));

	assert_eq!(Roots_JSON["root_all"], "");

	assert!(Roots_JSON.get("error").is_none());

	let Verify_JSON = Provenance::Shard::Verify_JSON(&Root, true);

	assert_eq!(Verify_JSON["shards"].as_array().map(Vec::len), Some(0));

	assert!(Verify_JSON.get("error").is_none());

	let Report_JSON = Provenance::Shard::Report_JSON(&Root);

	assert_eq!(Report_JSON["shards"].as_array().map(Vec::len), Some(0));

	assert_eq!(Report_JSON["shard_outcomes"].as_array().map(Vec::len), Some(0));

	assert_eq!(
		Report_JSON["certificate_outcomes"].as_array().map(Vec::len),
		Some(0)
	);

	assert!(Report_JSON["certificate_cache"].is_null());

	assert!(Report_JSON.get("error").is_none());

	LibraryMaintain::Performance::Metrics::Certificate::Record(
		"Cert.json",
		LibraryMaintain::Performance::Metrics::Certificate::Event::Hit,
	);

	let Absent_With_Cache = Provenance::Shard::Report_JSON(&Root);

	assert!(Absent_With_Cache.get("error").is_none());

	assert_eq!(Absent_With_Cache["shards"].as_array().map(Vec::len), Some(0));

	assert_eq!(Absent_With_Cache["certificate_cache"]["Hits"], 1);

	LibraryMaintain::Performance::Metrics::Certificate::Clear();

	let Outcomes_JSON =
		LibraryMaintain::Validate::Certificate::Outcomes_JSON(&Root);

	assert_eq!(Outcomes_JSON["outcomes"].as_array().map(Vec::len), Some(0));

	assert!(Outcomes_JSON["collector"].is_null());

	let Sample =
		LibraryMaintain::Performance::Metrics::Sample::Verification::Fn(
			&Root, None, None, None,
		);

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(&Sample);

	assert!(Sample.Shard_Roots.is_empty());

	assert!(Sample.Shard_Root_All.is_empty());

	assert!(Sample.Certificate.is_none());

	assert!(Sample.Outcomes.is_empty());

	if let Some(Verification) = Report.Verification.as_ref() {
		assert!(Verification.Shard_Roots.is_empty());

		assert!(Verification.Shard_Root_All.is_empty());

		assert!(Verification.Certificate.is_none());

		assert!(Verification.Certificate_Outcomes.is_empty());

		assert!(
			Verification
				.Shard_Provenance
				.iter()
				.all(|Each| Each.Root.is_empty())
		);
	}

	let Check = LibraryMaintain::Gate::Checks::Find("ShardProvenanceCheck")
		.expect("ShardProvenanceCheck row");

	assert!(
		(Check.Run)(&Root).is_ok(),
		"absent store has no shard rows to fail"
	);

	std::fs::create_dir_all(Root.join("Target")).expect("target directory");

	std::fs::write(Root.join("Target/Knowledge.redb"), b"not a redb store")
		.expect("corrupt store file");

	assert!(Provenance::Shard::Roots(&Root).is_err());

	assert!(Provenance::Shard::Snapshot(&Root).is_err());

	let Corrupt_Roots = Provenance::Shard::Roots_JSON(&Root);

	assert!(
		Corrupt_Roots["error"].as_str().is_some_and(|Each| !Each.is_empty())
	);

	assert_eq!(Corrupt_Roots["root_all"], "");

	assert_eq!(Corrupt_Roots["shards"].as_array().map(Vec::len), Some(0));

	let Corrupt_Report = Provenance::Shard::Report_JSON(&Root);

	assert!(
		Corrupt_Report["error"].as_str().is_some_and(|Each| !Each.is_empty())
	);

	assert_eq!(Corrupt_Report["shards"].as_array().map(Vec::len), Some(0));

	assert_eq!(
		Corrupt_Report["shard_outcomes"].as_array().map(Vec::len),
		Some(0)
	);

	assert_eq!(
		Corrupt_Report["certificate_outcomes"].as_array().map(Vec::len),
		Some(0)
	);

	assert!(Corrupt_Report["certificate_cache"].is_null());

	LibraryMaintain::Performance::Metrics::Certificate::Record(
		"Cert.json",
		LibraryMaintain::Performance::Metrics::Certificate::Event::Miss,
	);

	let Corrupt_With_Cache = Provenance::Shard::Report_JSON(&Root);

	assert!(
		Corrupt_With_Cache["error"]
			.as_str()
			.is_some_and(|Each| !Each.is_empty())
	);

	assert_eq!(Corrupt_With_Cache["certificate_cache"]["Misses"], 1);

	LibraryMaintain::Performance::Metrics::Certificate::Clear();

	let Corrupt_Verify = Provenance::Shard::Verify_JSON(&Root, true);

	assert!(
		Corrupt_Verify["error"].as_str().is_some_and(|Each| !Each.is_empty())
	);

	assert_eq!(Corrupt_Verify["root_all"], "");

	assert_eq!(Corrupt_Verify["shards"].as_array().map(Vec::len), Some(0));

	let Corrupt_Sample =
		LibraryMaintain::Performance::Metrics::Sample::Verification::Fn(
			&Root, None, None, None,
		);

	assert!(Corrupt_Sample.Shard_Roots.is_empty());

	assert!(Corrupt_Sample.Shard_Root_All.is_empty());

	let Corrupt_Metrics =
		LibraryMaintain::Performance::Metrics::Build::Fn(&Corrupt_Sample);

	if let Some(Verification) = Corrupt_Metrics.Verification.as_ref() {
		assert!(Verification.Shard_Roots.is_empty());

		assert!(Verification.Shard_Root_All.is_empty());
	}

	let Corrupt_Check =
		(Check.Run)(&Root).expect_err("an unreadable store must fail");

	assert!(Corrupt_Check.contains("shard provenance"), "{Corrupt_Check}");

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;
use TestSupport::Environment;

use crate::Support::Ledger::Scratch::Fn as Scratch;
