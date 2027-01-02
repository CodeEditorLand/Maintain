//! # Test::Provenance::Shard::ShardProvenanceGateCheckAndVerificationMetricsAreObservable: the ShardProvenanceCheck gate row verifies a sealed store, fails unsealed shards, is selected by shard inputs and exposes per-shard verification metrics.

/// The ShardProvenanceCheck gate row verifies a sealed store, fails unsealed shards, is selected by shard inputs and exposes per-shard verification metrics.
#[test]
fn ShardProvenanceGateCheckAndVerificationMetricsAreObservable() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("shard-provenance-gate-metrics");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",
		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	let Store_Path = Seed_Shard_Store(&Root);

	let Check = LibraryMaintain::Gate::Checks::Find("ShardProvenanceCheck")
		.expect("ShardProvenanceCheck row");

	assert!(Check.Needs_Root);

	assert!(
		!LibraryMaintain::Gate::Checks::Inputs("ShardProvenanceCheck")
			.is_empty()
	);

	assert!((Check.Run)(&Root).is_ok(), "a sealed store verifies clean");

	let Active_Shards = Provenance::Shard::Active_Names();

	assert_eq!(Active_Shards, LibraryMaintain::Validate::Shard::Names());

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Gate("ShardProvenanceCheck"),
		Active_Shards
	);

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

	// A direct write without resealing makes the dedicated gate check fail.
	Store::Contract::Command::Write(
		&Store_Path,
		&[Command_Row("test.command", 1), Command_Row("test.command.two", 2)],
	)
	.expect("mutate contract shard");

	let Failed = (Check.Run)(&Root).expect_err("an unsealed shard must fail");

	assert!(Failed.contains("shard provenance"), "{Failed}");

	// Changed Store/Shard and changed shard-table files select the gate row.
	for File in [
		"Substrate/Store/Source/Shard/Merkle.rs",
		"Substrate/Store/Source/Shard.rs",
		"Substrate/Store/Source/Contract/Service/Service.rs",
		"Target/Knowledge.redb#Contract.Command",
		"Element/Maintain/Configuration/Source/Provenance/Shard.rs",
		"Element/Maintain/Configuration/Source/Gate/Checks.rs",
	] {
		let Plan = LibraryMaintain::Validate::Select::Build_With_Changed(
			&Root,
			&LibraryMaintain::Validate::Select::Request {
				Changed: true,

				..Default::default()
			},
			vec![String::from(File)],
		)
		.expect("impact plan");

		assert!(
			Plan.Gates.iter().any(|Each| Each.Name == "ShardProvenanceCheck"),
			"{File} must select ShardProvenanceCheck: {:?}",
			Plan.Gates
		);
	}

	let Shard_Plan = LibraryMaintain::Validate::Select::Build_With_Changed(
		&Root,
		&LibraryMaintain::Validate::Select::Request {
			Shards: vec![String::from("Contract")],

			..Default::default()
		},
		Vec::new(),
	)
	.expect("explicit shard plan");

	assert_eq!(Shard_Plan.Shards.len(), 1);

	assert!(
		Shard_Plan.Gates.iter().any(|Each| Each.Name == "ShardProvenanceCheck"),
		"explicit shard Contract must select ShardProvenanceCheck: {:?}",
		Shard_Plan.Gates
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;
use TestSupport::Environment;

use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Shard::Command_Row::Fn as Command_Row;
use crate::Support::Shard::Seed_Shard_Store::Fn as Seed_Shard_Store;
