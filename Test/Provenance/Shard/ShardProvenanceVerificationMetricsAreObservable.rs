//! # Test::Provenance::Shard::ShardProvenanceVerificationMetricsAreObservable: sealed and unsealed shard stores expose per-shard verification metrics.

/// Sealed and unsealed shard stores expose per-shard verification metrics.
#[test]
fn ShardProvenanceVerificationMetricsAreObservable() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("shard-provenance-verification-metrics");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",
		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	let Store_Path = Seed_Shard_Store(&Root);

	let Active_Shards = Provenance::Shard::Active_Names();

	assert_eq!(Active_Shards, LibraryMaintain::Validate::Shard::Names());

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Store/Source/Contract/Service/Service.rs"
		),
		vec![String::from("Contract")]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Store/Source/Shard/Merkle.rs"
		),
		Active_Shards
	);

	assert!(!Provenance::Shard::Removed("Contract", &Active_Shards));

	assert!(Provenance::Shard::Removed("Retired", &Active_Shards));

	let Verify_JSON = Provenance::Shard::Verify_JSON(&Root, true);

	assert_eq!(Verify_JSON["shards"].as_array().map(Vec::len), Some(13));

	assert!(
		Verify_JSON["root_all"].as_str().is_some_and(|Each| !Each.is_empty())
	);

	assert!(
		Verify_JSON["shards"]
			.as_array()
			.expect("shard results")
			.iter()
			.all(|Each| Each["passed"] == true)
	);

	let Sample =
		LibraryMaintain::Performance::Metrics::Sample::Verification::Fn(
			&Root, None, None, None,
		);

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(&Sample);

	let Verification =
		Report.Verification.as_ref().expect("verification metrics");

	assert_eq!(Verification.Shard_Roots.len(), 13);

	assert!(!Verification.Shard_Root_All.is_empty());

	let Contract = Verification
		.Shard_Provenance
		.iter()
		.find(|Each| Each.Shard == "Contract")
		.expect("contract shard provenance row");

	assert!(!Contract.Root.is_empty());

	assert!(Contract.Runs >= 1);

	assert_eq!(
		Contract.Recomputed,
		Contract.Runs.saturating_sub(Contract.Hits)
	);

	assert_eq!(
		Verification.Shard_Provenance_Runs,
		Verification.Shard_Provenance.iter().map(|Each| Each.Runs).sum::<u64>()
	);

	let JSONL =
		LibraryMaintain::Performance::Metrics::Render::JSONL::Fn(&Report);

	assert!(
		JSONL
			.lines()
			.any(|Each| Each.contains("\"kind\":\"shard-provenance\""))
	);

	assert_eq!(
		JSONL
			.lines()
			.filter(|Each| Each.contains("\"kind\":\"shard-root\""))
			.count(),
		13
	);

	assert_eq!(
		JSONL
			.lines()
			.filter(|Each| Each.contains("\"kind\":\"certificate-row\""))
			.count(),
		Verification
			.Certificate
			.as_ref()
			.map(|Each| Each.Certificates.len())
			.unwrap_or(0)
	);

	// A direct write without resealing makes the verification report problems.
	Store::Contract::Command::Write(
		&Store_Path,
		&[Command_Row("test.command", 1), Command_Row("test.command.two", 2)],
	)
	.expect("mutate contract shard");

	let Problems = Provenance::Shard::All_Problems(&Root, true)
		.expect("unsealed store still verifies through the owner");

	assert!(
		!Problems.is_empty(),
		"a direct write without resealing must produce shard problems"
	);

	let Unsealed = Provenance::Shard::Verify_JSON(&Root, true);

	assert!(
		Unsealed["shards"]
			.as_array()
			.is_some_and(|Each| Each.iter().any(|Row| Row["passed"] == false)),
		"unsealed shard must fail verification: {Unsealed}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;
use TestSupport::Environment;

use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Shard::Command_Row::Fn as Command_Row;
use crate::Support::Shard::Seed_Shard_Store::Fn as Seed_Shard_Store;
