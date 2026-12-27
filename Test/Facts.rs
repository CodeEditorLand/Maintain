//! # LibraryMaintain::Test::Facts: Rest fact freshness, regeneration guards and command emission
//!
//! ## Contract
//!
//! - `Commands_Render_Emits_Every_Fact_Id_And_Skips_Empty`: the
//!   `Mountain::Fact::Commands` renderer emits every command id from the fact
//!   rows (deduplicated by id + side), counts them and never emits a row with
//!   an empty id.
//! - `Fresh_Snapshot_Passes_Then_Detects_Source_And_Table_Drift`: a fact tree
//!   with a matching manifest passes `Facts::Check`; editing an upstream source
//!   file reports `source-digest`; editing a table without updating the
//!   manifest reports `table-digest`.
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
		"ID":ID,
		"Module":Module,
		"Line":Line,
		"SourceSHA256":Source,
		"Side":Side,
		"Derivation":"oxc:registerCommand",
	})
}

/// Write a command fact table and its manifest into `Root`.
fn Fixture(Root:&PathBuf, Rows:&[serde_json::Value]) {
	let Directory = Root.join(Facts::Directory);

	std::fs::create_dir_all(&Directory).expect("fact dir");

	let Bytes = serde_json::to_vec_pretty(Rows).expect("fact json");

	std::fs::write(Directory.join("commands.json"), &Bytes)
		.expect("fact write");

	let mut Manifest = Manifest::New("test", "1");

	Manifest.Add_Table("commands.json", Rows.len(), &Bytes);

	Manifest.Write(&Directory).expect("manifest write");
}

#[test]
fn Commands_Render_Emits_Every_Fact_Id_And_Skips_Empty() {
	let Root = Temp("commands");

	let Fact = Root.join("commands.json");

	let Rows = vec![
		Row("addRootFolder", "vs/a.ts", 1, "browser", None),
		Row("addRootFolder", "vs/b.ts", 2, "browser", None),
		Row("agentPlugin.install", "vs/c.ts", 3, "node", None),
		Row("Restart", "vs/e.ts", 4, "browser", None),
		Row("", "vs/d.ts", 5, "browser", None),
	];

	std::fs::write(&Fact, serde_json::to_string_pretty(&Rows).expect("json"))
		.expect("write fact");

	let Text =
		LibraryMaintain::Build::Transaction::Mountain::Fact::Commands::Fn::Fn(
			&Fact,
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

	// Table drift: editing the table without committing a new manifest.
	let Path = Directory.join("commands.json");

	let Mutated = std::fs::read_to_string(&Path)
		.expect("read")
		.replace("synthetic.command", "synthetic.command.tampered");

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

	assert!(!Directory.join("manifest.json").exists());

	assert!(
		!Directory.join(".fact.lock").exists(),
		"read-only check must not take a generation lock"
	);
}

#[test]
fn Prelude_Implements_The_Hosted_Trait() {
	fn Assert_Prelude<T:Hosted::Derivation::Prelude>() {}

	Assert_Prelude::<Facts::Prelude>();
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
