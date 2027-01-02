//! # Test::Provenance::Shard::ShardMerkleRootsAndVerificationReuseUnchangedShardOutcomes: per-shard Merkle roots are deterministic and ordered, uncached verification matches Store Shard Verify, unchanged shards replay cached outcomes and resealing restores the pass.

/// Per-shard Merkle roots are deterministic and ordered, uncached verification matches Store Shard Verify, unchanged shards replay cached outcomes and resealing restores the pass.
#[test]
fn ShardMerkleRootsAndVerificationReuseUnchangedShardOutcomes() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("shard-merkle");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",
		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	let Store_Path = Seed_Shard_Store(&Root);

	let Names: Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| Each.Name().to_string())
		.collect();

	let Roots = Provenance::Shard::Roots(&Root).expect("shard roots");

	assert_eq!(
		Roots.iter().map(|(Name, _)| Name.clone()).collect::<Vec<_>>(),
		Names,
		"roots follow Store::Shard::All order"
	);

	assert_eq!(
		Roots,
		Provenance::Shard::Roots(&Root).expect("repeated shard roots"),
		"per-shard Merkle roots are deterministic"
	);

	let Root_All =
		Provenance::Shard::Root_All(&Root).expect("store shard root");

	assert_eq!(
		Root_All,
		Provenance::Shard::Root_All(&Root).expect("repeated store shard root")
	);

	let Contract_Root = Roots
		.iter()
		.find(|(Name, _)| Name == "Contract")
		.expect("contract root")
		.1
		.clone();

	let Upstream_Root = Roots
		.iter()
		.find(|(Name, _)| Name == "Upstream")
		.expect("upstream root")
		.1
		.clone();

	assert_ne!(Contract_Root, Upstream_Root);

	let Full = Store::Shard::Verify::Fn(&Store_Path).expect("full verify");

	assert!(Full.is_empty(), "{Full:?}");

	assert_eq!(
		Provenance::Shard::All_Problems(&Root, false)
			.expect("uncached shard verify"),
		Full,
		"uncached per-shard verification equals full-store Verify"
	);

	let First =
		Provenance::Shard::Verify(&Root, true).expect("first cached verify");

	assert_eq!(First.len(), Names.len());

	assert!(
		First.iter().all(|Each| Each.Passed && Each.Problems.is_empty()),
		"{First:?}"
	);

	assert!(
		First.iter().all(|Each| Each.Cache != Hosted::Stage::Cache_Status::Hit),
		"first pass computes every shard body"
	);

	let Second =
		Provenance::Shard::Verify(&Root, true).expect("second cached verify");

	for Each in &Second {
		let Before = First
			.iter()
			.find(|One| One.Shard == Each.Shard)
			.expect("matching first result");

		assert_eq!(Each.Root, Before.Root);

		assert_eq!(Each.Digest, Before.Digest);

		assert!(Each.Passed, "{}", Each.Shard);

		assert_eq!(
			Each.Cache,
			Hosted::Stage::Cache_Status::Hit,
			"{} must reuse its verified pass",
			Each.Shard
		);

		assert!(!Each.Recorded);
	}

	let Outcomes = LibraryMaintain::Validate::Incremental::Outcomes(&Root);

	let Shard_Rows: Vec<_> = Outcomes
		.iter()
		.filter(|Each| Each.Stage == Provenance::Shard::Stage)
		.collect();

	assert_eq!(Shard_Rows.len(), Names.len(), "{Shard_Rows:?}");

	for Name in &Names {
		assert!(
			Shard_Rows.iter().any(|Each| &Each.Name == Name && Each.Passed),
			"shared Outcomes ledger lists shard {Name}"
		);
	}

	let Report = Provenance::Report::JSON_With(&[], 0, false, &Second);

	assert_eq!(
		Report["shards"].as_array().map(Vec::len),
		Some(Names.len()),
		"JSON_With surfaces per-shard results"
	);

	assert!(Provenance::Report::JSON(&[], 0, false).get("shards").is_none());

	// Mutate one shard without resealing: only that shard recomputes and fails;
	// every other shard replays its verified pass.
	Store::Contract::Command::Write(
		&Store_Path,
		&[Command_Row("test.command", 1), Command_Row("test.command.two", 2)],
	)
	.expect("mutate contract shard");

	let Changed =
		Provenance::Shard::Verify(&Root, true).expect("changed shard verify");

	let Contract = Changed
		.iter()
		.find(|Each| Each.Shard == "Contract")
		.expect("contract result");

	assert!(!Contract.Passed);

	assert!(!Contract.Problems.is_empty());

	assert_eq!(Contract.Cache, Hosted::Stage::Cache_Status::Miss);

	for Each in &Changed {
		if Each.Shard == "Contract" {
			continue;
		}

		assert!(Each.Passed, "{}", Each.Shard);

		assert_eq!(
			Each.Cache,
			Hosted::Stage::Cache_Status::Hit,
			"{} must not recompute for another shard's change",
			Each.Shard
		);
	}

	let Full_After = Store::Shard::Verify::Fn(&Store_Path)
		.expect("full verify after mutation");

	assert!(!Full_After.is_empty());

	assert_eq!(
		Provenance::Shard::All_Problems(&Root, true).expect("cached problems"),
		Full_After,
		"cached per-shard problems equal full-store Verify"
	);

	// Reseal: the prior failure was never recorded, so the changed shard
	// recomputes, passes, and only then becomes reusable.
	assert!(
		Store::Shard::Seal::Fn(
			&Store_Path,
			Store::Shard::Enum::StoreShardEnum::Contract
		)
		.expect("reseal contract")
	);

	let Resealed =
		Provenance::Shard::Verify(&Root, true).expect("resealed verify");

	let Contract = Resealed
		.iter()
		.find(|Each| Each.Shard == "Contract")
		.expect("resealed contract result");

	assert!(Contract.Passed);

	assert_eq!(Contract.Cache, Hosted::Stage::Cache_Status::Miss);

	assert!(Resealed.iter().all(|Each| Each.Passed));

	assert!(
		Provenance::Shard::All_Problems(&Root, true)
			.expect("cached problems after reseal")
			.is_empty()
	);

	let Again =
		Provenance::Shard::Verify(&Root, true).expect("reused resealed verify");

	assert_eq!(
		Again
			.iter()
			.find(|Each| Each.Shard == "Contract")
			.expect("reused contract result")
			.Cache,
		Hosted::Stage::Cache_Status::Hit
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;
use TestSupport::Environment;

use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Shard::Command_Row::Fn as Command_Row;
use crate::Support::Shard::Seed_Shard_Store::Fn as Seed_Shard_Store;
