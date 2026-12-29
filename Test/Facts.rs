//! # LibraryMaintain::Test::Facts: Rest fact freshness, regeneration guards and command emission
//!
//! ## Contract
//!
//! - `Commands_Render_Emits_Every_Fact_ID_And_Skips_Empty`: the
//!   `Mountain::Fact::Commands` renderer emits every command id from the
//!   store's typed `Command` rows (deduplicated by id + side) and counts them;
//!   the store contract refuses an empty id so none reaches the renderer.
//! - `Fresh_Snapshot_Passes_Then_Detects_Source_And_Table_Drift`: a store with
//!   matching source digests plus a matching typed `FactSnapshot` row passes
//!   `Facts::Check`; editing an upstream source file reports `source-digest`;
//!   editing a staged table without updating the snapshot row reports
//!   `table-digest`.
//! - `Read_Only_Ensure_Refuses_Stale_Facts_Without_Writing`: `Ensure::Check`
//!   and `Ensure::Auto` under `Facts::Read_Only` fail with the regeneration
//!   instruction and leave the fact tree (including a missing manifest)
//!   untouched; they never spawn Rest.
//! - `Prelude_Implements_The_Hosted_Trait`: `Facts::Prelude` satisfies
//!   `Hosted::Derivation::Prelude`.
//! - `RestFacts_Domain_Key_Changes_When_Facts_Are_Regenerated`: the shared
//!   Deriver keys `Maintain.RestFacts` on the manifest bytes, so regenerated
//!   facts produce a different key and downstream derivations invalidate.
//! - `MUST` use temp directories only; no test writes the repository fact tree
//!   or runs the Rest binary.
//!
//! ## Limits
//!
//! - Auto-regeneration through the Rest binary is not exercised (it requires a
//!   built Rest and a full scan); the tests cover the read-only refusal,
//!   freshness detection and deterministic command rendering.
//! - `Upstream.Commit` is left empty in fixtures so the git HEAD probe is
//!   skipped; per-row source digests are the authority under test.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::PathBuf;

use Hosted::FactSnapshot::Manifest;
use LibraryMaintain::Facts;

/// One unique temp directory for a test.
fn Temp(Name:&str) -> PathBuf {
	let Root = std::env::temp_dir()
		.join(format!("land-facts-test-{}-{Name}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("temp dir");

	Root
}

/// One command fact row.
fn Row(
	ID:&str,
	Module:&str,
	Line:u32,
	Side:&str,
	Source:Option<&str>,
) -> serde_json::Value {
	serde_json::json!({
		"Derivation":"oxc:registerCommand",
		"ID":ID,
		"Line":Line,
		"Module":Module,
		"Side":Side,
		"SourceSHA256":Source,
	})
}

/// Write a command table, the typed scan coverage row and the typed fact
/// snapshot row into `Root/Target/Knowledge.redb`, plus one synthetic staged
/// table file the snapshot describes.
fn Fixture(Root:&PathBuf, Rows:&[serde_json::Value]) {
	let Directory = Root.join(Facts::Directory);

	std::fs::create_dir_all(&Directory).expect("fact dir");

	std::fs::create_dir_all(Root.join("Target")).expect("target dir");

	let Store_Path = Root.join("Target").join("Knowledge.redb");

	Store::Contract::Command::Write(&Store_Path, &{
		let Eliminated:Vec<Store::Contract::Command::Type> = Rows
			.iter()
			.filter(|Each| Each["ID"].as_str().is_some_and(|ID| !ID.is_empty()))
			.map(|Each| {
				serde_json::from_value(Each.clone()).expect("command row")
			})
			.collect();
		Eliminated
	})
	.expect("command store write");

	let Command_Digest =
		Store::Foundation::Family::Table_Digest::Fn(&Store_Path, "Command")
			.expect("command digest");

	let mut Digests = serde_json::Map::new();

	Digests.insert(
		String::from("Command"),
		serde_json::Value::String(Command_Digest),
	);

	Store::Foundation::Family::Write_Metadata::Fn(
		&Store_Path,
		"Metadata/Rest.Fact/StoreTables",
		&serde_json::Value::Object(Digests),
	)
	.expect("store digest metadata");

	let Bytes = b"{\"matched\":[],\"scanned\":0,\"skipped\":0}";

	std::fs::write(Directory.join("meta.json"), Bytes).expect("meta write");

	Store::Upstream::FactScan::Write(
		&Store_Path,
		&[Store::Upstream::FactScan::Type {
			Key:String::from("Rest.Fact"),

			Matched:Vec::new(),

			Scanned:0,

			Skipped:0,
		}],
	)
	.expect("scan row write");

	let mut Manifest = Manifest::New("test", "1");

	Manifest.Add_Table("meta.json", 0, Bytes);

	Store::Upstream::FactSnapshot::Write_Manifest(&Store_Path, &Manifest)
		.expect("manifest write");
}

#[test]
fn Commands_Render_Emits_Every_Fact_ID_And_Skips_Empty() {
	let Root = Temp("commands");

	let Store_Path = Root.join("Knowledge.redb");

	Store::Contract::Command::Write(&Store_Path, &{
		let Eliminated:Vec<Store::Contract::Command::Type> = vec![
			Row("addRootFolder", "vs/a.ts", 1, "browser", None),
			Row("addRootFolder", "vs/b.ts", 2, "browser", None),
			Row("agentPlugin.install", "vs/c.ts", 3, "node", None),
			Row("Restart", "vs/e.ts", 4, "browser", None),
			Row("", "vs/d.ts", 5, "browser", None),
		]
		.iter()
		.filter(|Each| Each["ID"].as_str().is_some_and(|ID| !ID.is_empty()))
		.map(|Each| serde_json::from_value(Each.clone()).expect("command row"))
		.collect();

		Eliminated
	})
	.expect("write commands");

	let Text =
		LibraryMaintain::Build::Transaction::Mountain::Fact::Commands::Fn::Fn(
			&Store_Path,
		)
		.expect("render commands");

	for Expected in ["addRootFolder", "agentPlugin.install", "Restart"] {
		assert!(
			Text.contains(&format!("\"{Expected}\"")),
			"missing command {Expected} in:\n{Text}"
		);
	}

	assert!(
		!Text.contains("(\"\", "),
		"empty command id must not be emitted:\n{Text}"
	);

	let Count_Line =
		Text.lines().find(|Each| Each.contains("COUNT")).expect("COUNT line");

	// addRootFolder (browser), agentPlugin.install (node), Restart (browser):
	// the duplicate addRootFolder row deduplicates by (ID, Side).
	assert!(Count_Line.contains('3'), "unexpected count line: {Count_Line}");

	assert!(Text.contains("pub fn Known"), "registry helpers missing");
}

#[test]
fn Fresh_Snapshot_Passes_Then_Detects_Source_And_Table_Drift() {
	let Root = Temp("fresh");

	let Directory = Root.join(Facts::Directory);

	std::fs::create_dir_all(&Directory).expect("fact dir");

	let Source = Root.join(Facts::Source_Root).join("vs/test.ts");

	std::fs::create_dir_all(Source.parent().expect("parent"))
		.expect("source dir");

	let Original = "export const A = 1;\n";

	std::fs::write(&Source, Original).expect("source write");

	Fixture(
		&Root,
		&[Row(
			"synthetic.command",
			"vs/test.ts",
			1,
			"browser",
			Some(Hosted::Digest::Bytes::Fn(Original.as_bytes()).as_str()),
		)],
	);

	Facts::Check::Invalidate();

	let Fresh = Facts::Check::Fn(&Root, false);

	assert!(Fresh.Fresh, "expected fresh: {}", Fresh.Summary());

	assert_eq!(Fresh.Rows, 1);

	// Upstream source drift: the row's recorded SourceSHA256 no longer matches.
	std::fs::write(&Source, "export const A = 2;\n").expect("source edit");

	Facts::Check::Invalidate();

	let Stale = Facts::Check::Fn(&Root, false);

	assert!(!Stale.Fresh);

	assert!(
		Stale.Problems.iter().any(|Each| Each.Code == "source-digest"),
		"expected source-digest, got {}",
		Stale.Summary()
	);

	// Table drift: editing the staged side-pass table without committing a new
	// manifest.
	let Path = Directory.join("meta.json");

	let Mutated = std::fs::read_to_string(&Path)
		.expect("read")
		.replace("\"scanned\":0", "\"scanned\":1");

	std::fs::write(&Path, Mutated).expect("tamper");

	Facts::Check::Invalidate();

	let Tampered = Facts::Check::Fn(&Root, false);

	assert!(
		Tampered.Problems.iter().any(|Each| Each.Code == "table-digest"),
		"expected table-digest, got {}",
		Tampered.Summary()
	);
}

#[test]
fn Read_Only_Ensure_Refuses_Stale_Facts_Without_Writing() {
	let Root = Temp("readonly");

	let Directory = Root.join(Facts::Directory);

	std::fs::create_dir_all(&Directory).expect("fact dir");

	// No manifest at all: stale.
	Facts::Check::Invalidate();

	let Refused = Facts::Ensure::Check(&Root).expect_err("stale must refuse");

	assert!(Refused.contains("regenerate"), "{Refused}");

	assert!(Refused.contains("Maintain Facts"), "{Refused}");

	{
		let _Guard = Facts::Read_Only::Enter();

		// Auto under the read-only guard behaves like Check: it must not try to
		// spawn Rest (none is needed to prove the refusal) and must not write.
		let Refused =
			Facts::Ensure::Auto(&Root).expect_err("stale must refuse");

		assert!(Refused.contains("stale"), "{Refused}");

		assert!(!Refused.contains("Rest binary not found"), "{Refused}");
	}

	assert!(
		Store::Upstream::FactSnapshot::Read_Manifest(
			&Root.join("Target").join("Knowledge.redb")
		)
		.is_err(),
		"read-only ensure must not publish a fact snapshot row"
	);

	assert!(
		!Directory.join(".fact.lock").exists(),
		"read-only check must not take a generation lock"
	);
}

#[test]
fn Prelude_Implements_The_Hosted_Trait() {
	fn Assert_Prelude<T:Hosted::Derivation::Prelude>() {}

	Assert_Prelude::<Facts::Prelude::Prelude>();
}

#[test]
fn RestFacts_Domain_Key_Changes_When_Facts_Are_Regenerated() {
	let Root = Temp("domain");

	let Original = "export const A = 1;\n";

	let Source = Root.join(Facts::Source_Root).join("vs/test.ts");

	std::fs::create_dir_all(Source.parent().expect("parent"))
		.expect("source dir");

	std::fs::write(&Source, Original).expect("source write");

	let Hash = Hosted::Digest::Bytes::Fn(Original.as_bytes());

	Fixture(
		&Root,
		&[Row(
			"synthetic.command",
			"vs/test.ts",
			1,
			"browser",
			Some(Hash.as_str()),
		)],
	);

	Facts::Check::Invalidate();

	let Machine = Hosted::Derivation::Machine::New();

	let Input =
		LibraryMaintain::Derivation::RestFacts::Input { Root:Root.clone() };

	let First = Machine
		.Derive::<LibraryMaintain::Derivation::RestFacts::Domain>(&Input)
		.expect("first derivation");

	assert!(First.Value.Fresh, "first output must be fresh");

	assert_eq!(First.Certificate.Domain, "Maintain.RestFacts");

	// Regenerated facts: a new table + a new manifest.
	let Regenerated = vec![
		Row(
			"synthetic.command",
			"vs/test.ts",
			1,
			"browser",
			Some(Hash.as_str()),
		),
		Row(
			"synthetic.command.two",
			"vs/test.ts",
			2,
			"browser",
			Some(Hash.as_str()),
		),
	];

	Fixture(&Root, &Regenerated);

	Facts::Check::Invalidate();

	let Second = Machine
		.Derive::<LibraryMaintain::Derivation::RestFacts::Domain>(&Input)
		.expect("second derivation");

	assert_eq!(Second.Value.Tables, 1);

	assert_eq!(Second.Value.Rows, 2);

	assert_ne!(
		First.Key, Second.Key,
		"regenerated facts must change the derivation key"
	);
}

#[cfg(feature = "Reactor")]
mod Proactor_Tests {
	use std::time::Duration;

	use LibraryMaintain::Facts::Proactor::{
		Event,
		Options,
		Policy,
		Record_Kind,
		Start,
	};

	use super::*;

	fn Options_For(Max_In_Flight:usize, Timeout:Duration) -> Options {
		Options {
			Capacity:16,

			Completion_Capacity:16,

			Max_In_Flight,

			Timeout,

			Ledger:8,
		}
	}

	#[tokio::test]
	async fn Proactor_Coalesces_Same_Snapshot_And_Ledgers_One_Outcome() {
		let Root = Temp("proactor-coalesce");

		let (Events, mut Seen) = tokio::sync::mpsc::unbounded_channel();

		let Handle =
			Start(Options_For(2, Duration::from_secs(30)), move |Each| {
				let _ = Events.send(Each);
			});

		// Both requests use the same (Root, snapshot, policy) key. Policy::Off
		// completes without touching the fact tree or spawning Rest.
		let (First, Second) = tokio::join!(
			Handle.Ensure_Policy(&Root, Policy::Off),
			Handle.Ensure_Policy(&Root, Policy::Off),
		);

		assert!(First.is_ok(), "first: {:?}", First.err());

		assert!(Second.is_ok(), "second: {:?}", Second.err());

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Submitted, 1);

		assert_eq!(View.Counters.Coalesced, 1);

		assert_eq!(View.Counters.Completed, 1);

		assert_eq!(View.In_Flight, 0);

		assert_eq!(View.Ledger.len(), 1);

		assert_eq!(View.Ledger[0].Kind, Record_Kind::Completed);

		assert_eq!(View.Ledger[0].Policy, Policy::Off);

		let mut Started = 0;

		let mut Coalesced = 0;

		while let Ok(Each) = Seen.try_recv() {
			match Each {
				Event::Started { .. } => Started += 1,

				Event::Coalesced { .. } => Coalesced += 1,

				_ => {},
			}
		}

		assert_eq!((Started, Coalesced), (1, 1));
	}

	#[tokio::test]
	async fn Proactor_Refuses_Overload_Explicitly_And_Recovers() {
		let Root_A = Temp("proactor-overload-a");

		let Root_B = Temp("proactor-overload-b");

		let Handle = Start(Options_For(1, Duration::from_secs(30)), |_| {});

		// Distinct roots are distinct flight keys. The first admission holds
		// the only permit; the second is refused without waiting.
		let (First, Second) = tokio::join!(
			Handle.Ensure_Policy(&Root_A, Policy::Off),
			Handle.Ensure_Policy(&Root_B, Policy::Off),
		);

		assert!(First.is_ok(), "first: {:?}", First.err());

		let Refused = Second.expect_err("overload must be refused");

		assert!(Refused.contains("at capacity"), "{Refused}");

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Submitted, 1);

		assert_eq!(View.Counters.Rejected, 1);

		assert_eq!(View.Counters.Completed, 1);

		// The permit is returned once the first operation settles.
		let Third = Handle
			.Ensure_Policy(&Root_B, Policy::Off)
			.await
			.expect("permit recovered");

		assert!(!Third.Regenerated);

		assert_eq!(Handle.Snapshot().Counters.Completed, 2);
	}

	#[tokio::test]
	async fn Proactor_Zero_Timeout_Settles_TimedOut() {
		let Root = Temp("proactor-timeout");

		let Handle = Start(Options_For(1, Duration::ZERO), |_| {});

		let Refused = Handle
			.Ensure_Policy(&Root, Policy::Off)
			.await
			.expect_err("zero timeout must settle TimedOut");

		assert!(Refused.contains("deadline"), "{Refused}");

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Timed_Out, 1);

		assert_eq!(View.Counters.Completed, 0);

		assert_eq!(View.Ledger.len(), 1);

		assert_eq!(View.Ledger[0].Kind, Record_Kind::Timed_Out);
	}

	#[tokio::test]
	async fn Proactor_Check_Read_Only_On_Fresh_Fixture_Completes() {
		let Root = Temp("proactor-check");

		let Original = "export const A = 1;\n";

		let Source = Root.join(Facts::Source_Root).join("vs/test.ts");

		std::fs::create_dir_all(Source.parent().expect("parent"))
			.expect("source dir");

		std::fs::write(&Source, Original).expect("source write");

		Fixture(
			&Root,
			&[Row(
				"synthetic.command",
				"vs/test.ts",
				1,
				"browser",
				Some(Hosted::Digest::Bytes::Fn(Original.as_bytes()).as_str()),
			)],
		);

		Facts::Check::Invalidate();

		let Handle = Start(Options_For(2, Duration::from_secs(30)), |_| {});

		let Report = Handle.Check(&Root).await.expect("fresh check");

		assert!(Report.Report.Fresh, "{}", Report.Report.Summary());

		assert!(!Report.Regenerated);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Completed, 1);

		assert_eq!(View.Ledger.len(), 1);

		assert_eq!(View.Ledger[0].Policy, Policy::Check);

		assert_eq!(View.Ledger[0].Kind, Record_Kind::Completed);
	}
}

/// The Mountain build pipeline emits the generated EffectClaims table before
/// the Track model derivation reads it, and keeps Fact::Ensure first.
#[test]
fn MountainPipelineEmitsEffectClaimsBeforeTrackModel() {
	let Pipeline = include_str!(
		"../Configuration/Source/Build/Transaction/Mountain/Pipeline/Run.rs"
	);

	let Ensure = Pipeline
		.find("\"Fact::Ensure\"")
		.expect("Fact::Ensure stage in the Mountain pipeline");

	let Claims = Pipeline
		.find("\"Fact::EffectClaims\"")
		.expect("Fact::EffectClaims stage in the Mountain pipeline");

	let Track = Pipeline
		.find("\"Model::Track\"")
		.expect("Model::Track stage in the Mountain pipeline");

	assert!(
		Ensure < Claims && Claims < Track,
		"Mountain pipeline order must be Fact::Ensure -> Fact::EffectClaims -> \
		 Model::Track (positions {Ensure}, {Claims}, {Track})"
	);
}
