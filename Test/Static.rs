//! # LibraryMaintain::Test::Static: the miner round and its gate
//!
//! ## Contract
//!
//! - `LibraryMaintain::Mine::Round::Fn(&Store, None, true) -> Result<String,
//!   String>`: over a seeded store whose checks fail, returns `Err` naming the
//!   refusal and the first diagnostic (`Rails_Current`) and writes no
//!   candidate.
//! - `LibraryMaintain::Mine::Propose::Fn(&Store, &Mined, &Candidates, DryRun)`:
//!   proposes `motif-registerFoo` once with subject `registerFoo`, status
//!   `Proposed` and gate `Rest-facts`, writes nothing under `DryRun`, and
//!   returns empty when the candidate already exists.
//! - `LibraryMaintain::Mine::Promote::Fn(&Store, &ID)`: refuses a candidate
//!   before admission; after `Admit`, writes the claimed `FactKind` row (`Node`
//!   `CallExpression`, `Arg` `0`) and claims the mined motif.
//! - `LibraryMaintain::Mine::Ignore::Fn(&Store, &Motif, &Why)`: records an
//!   `Ignore` decision with gate `review` and claims the motif; refuses an
//!   absent motif.
//! - `LibraryMaintain::Mine::Triage::Fn(&Store, &Why)`: records and claims
//!   every unclaimed motif, reporting `ignored=1` then `ignored=0` on a repeat.
//! - `LibraryMaintain::Mine::Split::Fn(&Store, Units, &Dir)` / `Eval(&Dir)`:
//!   splits six sessions identically into `Train.jsonl` and `Eval.jsonl` (each
//!   session on one side), refuses `Units == 0`, and evaluates with `chain=ok`.
//! - `MUST NOT` write under a dry run or repeat a proposed motif (mechanism:
//!   `DryRun` branches and the candidate-id filter).
//!
//! ## Limits
//!
//! - Proves one mined motif in one seeded scratch store; it does not test
//!   multiple motifs, multiple turns per session or a failing eval chain.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: `Fixture`, `Seed` and the `Template` module (the `M!` lexeme)
//! build and seed the scratch store for the six test cases.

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

use std::path::{Path, PathBuf};

/// The `M!` lexeme macro, included from `Configuration/Source/Lexeme.rs`.
#[macro_use]
#[path = "../Configuration/Source/Lexeme.rs"]
mod Template;

/// A scratch directory that holds one test's `Knowledge.redb` store.
struct Fixture {
	/// The scratch directory path.
	Root:PathBuf,
}

impl Fixture {
	/// Create a fresh scratch directory for one test, removing any leftover.
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("maintain-env-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch directory");

		Self { Root }
	}

	/// The path of the test's `Knowledge.redb` store inside the scratch
	/// directory.
	fn Store(&self) -> PathBuf { self.Root.join("Knowledge.redb") }
}

impl Drop for Fixture {
	/// Remove the scratch directory when the fixture is dropped.
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// Write the default capability, composition, selection and route rows and one
/// unclaimed mined motif.
fn Seed(Store:&Path) {
	Tabular::Open::Write(Store).expect("creates the scratch store");

	Store::Capability::Write(Store, &Store::Capability::Defaults())
		.expect("capabilities");

	Store::Composition::Write(Store, &Store::Composition::Defaults())
		.expect("compositions");

	Store::Selection::Write(Store, &Store::Selection::Defaults())
		.expect("selections");

	Store::Route::Write(Store, &Store::Route::Defaults()).expect("routes");

	Store::Mined::Write(
		Store,
		&[Store::Mined::Type {
			Claimed:false,

			Count:5,

			Modules:2,

			Motif:String::from("registerFoo"),

			Sample:String::from("vs/example.ts:1"),
		}],
	)
	.expect("mined");
}

/// Assert a dry round over a store failing its checks is refused, names the
/// first diagnostic and writes no candidate.
#[test]
fn a_dry_run_refuses_a_store_that_fails_its_checks() {
	let Fixture = Fixture::New("dry");

	let Store = Fixture.Store();

	Seed(&Store);

	let Err(Why) = LibraryMaintain::Mine::Round::Fn(&Store, None, true) else {
		panic!("the round must be refused on an unseeded store");
	};

	assert!(Why.contains("the round is refused"), "{Why}");

	assert!(
		Why.contains("Rails_Current"),
		"the refusal names the first diagnostic: {Why}"
	);

	assert!(
		M!(Store::Candidate::Read(&Store) |> Default).is_empty(),
		"a dry run writes no candidate"
	);
}

/// Assert `Propose` writes one `Proposed` candidate once, writes nothing on a
/// dry run and returns empty on a repeat.
#[test]
fn proposing_advances_and_is_idempotent() {
	let Fixture = Fixture::New("propose");

	let Store = Fixture.Store();

	Seed(&Store);

	let Mined = M!(Store::Mined::Read(&Store) |> Default);

	assert_eq!(
		LibraryMaintain::Mine::Propose::Fn(&Store, &Mined, &[], true)
			.expect("dry propose"),
		vec![String::from("motif-registerFoo")]
	);

	assert!(
		M!(Store::Candidate::Read(&Store) |> Default).is_empty(),
		"a dry propose writes nothing"
	);

	assert_eq!(
		LibraryMaintain::Mine::Propose::Fn(&Store, &Mined, &[], false)
			.expect("propose"),
		vec![String::from("motif-registerFoo")]
	);

	let Candidates = M!(Store::Candidate::Read(&Store) |> Default);

	assert_eq!(Candidates.len(), 1, "one proposed candidate");

	assert_eq!(Candidates[0].ID, "motif-registerFoo");

	assert_eq!(Candidates[0].Subject, "registerFoo");

	assert_eq!(Candidates[0].Status, "Proposed");

	assert_eq!(Candidates[0].Gate, "Rest-facts");

	assert!(
		LibraryMaintain::Mine::Propose::Fn(&Store, &Mined, &Candidates, false)
			.expect("second")
			.is_empty(),
		"an already proposed motif is not proposed again"
	);
}

/// Assert `Promote` refuses an unadmitted candidate, then writes the claimed
/// `FactKind` row and claims the motif after admission.
#[test]
fn promoting_needs_admission_and_writes_the_kind() {
	let Fixture = Fixture::New("promote");

	let Store = Fixture.Store();

	Seed(&Store);

	let Mined = M!(Store::Mined::Read(&Store) |> Default);

	let ID = LibraryMaintain::Mine::Propose::Fn(&Store, &Mined, &[], false)
		.expect("propose")
		.remove(0);

	assert!(
		LibraryMaintain::Mine::Promote::Fn(&Store, &ID).is_err(),
		"a proposed candidate is not promoted before admission"
	);

	Store::Candidate::Admit(&Store, &ID, "review", "in", "out")
		.expect("admits");

	let Text =
		LibraryMaintain::Mine::Promote::Fn(&Store, &ID).expect("promotes");

	assert!(Text.contains("promoted	candidate=motif-registerFoo"), "{Text}");

	assert!(Text.contains("factkind=registerFoo"), "{Text}");

	let Kinds = M!(Store::FactKind::Read(&Store) |> Default);

	let Row = Kinds
		.iter()
		.find(|Each| Each.ID == "registerFoo")
		.expect("the fact kind row is written");

	assert_eq!(Row.Callee, "registerFoo");

	assert_eq!(Row.Node, "CallExpression");

	assert_eq!(Row.Arg, "0");

	assert!(Row.Claimed, "the promoted kind is claimed");

	assert!(
		M!(Store::Mined::Read(&Store) |> Default)
			.iter()
			.any(|Each| Each.Motif == "registerFoo" && Each.Claimed),
		"the mined motif is claimed"
	);
}

/// Assert `Ignore` records the `Ignore` decision, claims the motif and
/// refuses an absent motif.
#[test]
fn ignoring_a_motif_records_a_decision_and_claims_it() {
	let Fixture = Fixture::New("ignore");

	let Store = Fixture.Store();

	Seed(&Store);

	let Text = LibraryMaintain::Mine::Ignore::Fn(
		&Store,
		"registerFoo",
		"not a fact kind",
	)
	.expect("ignore");

	assert!(Text.contains("ignored	decision=Ignore-registerFoo"), "{Text}");

	let Decisions = M!(Store::Decision::Read(&Store) |> Default);

	let Row = Decisions
		.iter()
		.find(|Each| Each.ID == "Ignore-registerFoo")
		.expect("the decision is recorded");

	assert_eq!(Row.Subject, "registerFoo");

	assert_eq!(Row.Kind, "Ignore");

	assert_eq!(Row.Why, "not a fact kind");

	assert_eq!(Row.Gate, "review");

	assert!(
		M!(Store::Mined::Read(&Store) |> Default)
			.iter()
			.any(|Each| Each.Motif == "registerFoo" && Each.Claimed),
		"the ignored motif is claimed"
	);

	assert!(
		LibraryMaintain::Mine::Ignore::Fn(&Store, "absentMotif", "why")
			.is_err(),
		"an absent motif is refused"
	);
}

/// Assert `Triage` ignores every unclaimed motif once and reports `ignored=0`
/// on a second run.
#[test]
fn triage_ignores_every_unclaimed_motif() {
	let Fixture = Fixture::New("triage");

	let Store = Fixture.Store();

	Seed(&Store);

	let Text =
		LibraryMaintain::Mine::Triage::Fn(&Store, "below declaration frontier")
			.expect("triage");

	assert!(Text.contains("triage\tignored=1"), "{Text}");

	assert!(
		M!(Store::Mined::Read(&Store) |> Default)
			.iter()
			.all(|Each| Each.Claimed),
		"every motif is claimed"
	);

	let Decisions = M!(Store::Decision::Read(&Store) |> Default);

	let Row = Decisions
		.iter()
		.find(|Each| Each.ID == "Ignore-registerFoo")
		.expect("the ignore decision is recorded");

	assert_eq!(Row.Kind, "Ignore");

	assert_eq!(Row.Why, "below declaration frontier");

	let Again = LibraryMaintain::Mine::Triage::Fn(&Store, "again")
		.expect("second triage");

	assert!(Again.contains("triage\tignored=0"), "{Again}");
}

/// Assert `Split` is deterministic across runs, puts each session on one side,
/// refuses zero units and `Eval` reports `chain=ok`.
#[test]
fn splitting_sessions_is_deterministic() {
	let Fixture = Fixture::New("split");

	let Store = Fixture.Store();

	Tabular::Open::Write(&Store).expect("creates the scratch store");

	for Index in 0..6 {
		let ID = format!("session-{Index}");

		Store::Session::Ensure(&Store, &ID, "t0", "1", "Active")
			.expect("session");

		Store::Turn::Record(
			&Store,
			&ID,
			"Model",
			"state",
			&[],
			"in",
			"out",
			&[],
			"ok",
		)
		.expect("turn");
	}

	let A = Fixture.Root.join("A");

	let B = Fixture.Root.join("B");

	let First =
		LibraryMaintain::Mine::Split::Fn(&Store, 2, &A).expect("split A");

	assert_eq!(
		First.split(" out=").next(),
		LibraryMaintain::Mine::Split::Fn(&Store, 2, &B)
			.expect("split B")
			.split(" out=")
			.next(),
		"the same store splits the same way (same counts and digest)"
	);

	assert!(First.contains("split	train="), "{First}");

	let Train_A =
		std::fs::read_to_string(A.join("Train.jsonl")).expect("train");

	let Eval_A = std::fs::read_to_string(A.join("Eval.jsonl")).expect("eval");

	assert_eq!(
		Train_A,
		std::fs::read_to_string(B.join("Train.jsonl")).expect("train"),
		"train is identical across runs"
	);

	assert_eq!(
		Eval_A,
		std::fs::read_to_string(B.join("Eval.jsonl")).expect("eval"),
		"eval is identical across runs"
	);

	assert_eq!(
		(Train_A.lines().count() + Eval_A.lines().count()),
		6,
		"every session lands on one side"
	);

	for Index in 0..6 {
		let ID = format!("session-{Index}");

		let In_Eval = Eval_A.contains(&ID);

		assert!(
			Train_A.contains(&ID) ^ In_Eval,
			"session `{ID}` is on exactly one side"
		);
	}

	assert!(
		LibraryMaintain::Mine::Split::Fn(&Store, 0, &A).is_err(),
		"a zero split is refused"
	);

	let Evaluated =
		LibraryMaintain::Mine::Eval::Fn(&A).expect("evaluates the split");

	assert!(Evaluated.contains("eval	sessions="), "{Evaluated}");

	assert!(Evaluated.contains("chain=ok"), "{Evaluated}");
}
