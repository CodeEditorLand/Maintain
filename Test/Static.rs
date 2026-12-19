//! # Maintain::Test::Static: the miner round and its gate
//!
//! ## What this is
//!
//! The Maintain environment over the assembly port: a scratch store with one
//! mined motif; the gate refuses a store that fails its checks (naming the
//! first diagnostics), and the proposal helper advances the frontier without
//! repeating itself.
//!
//! ## What it refuses
//!
//! - Nothing at this level: an assertion failure fails the test.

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

#[macro_use]
#[path = "../Configuration/Source/Lexeme.rs"]
mod Template;

struct Fixture {
	Root:PathBuf,
}

impl Fixture {
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("maintain-env-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch directory");

		Self { Root }
	}

	fn Store(&self) -> PathBuf { self.Root.join("Knowledge.redb") }
}

impl Drop for Fixture {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

fn Seed(Store:&Path) {
	Store::Open::Write(Store).expect("creates the scratch store");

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
			Motif:String::from("registerFoo"),

			Count:5,

			Modules:2,

			Sample:String::from("vs/example.ts:1"),

			Claimed:false,
		}],
	)
	.expect("mined");
}

#[test]
fn a_dry_run_refuses_a_store_that_fails_its_checks() {
	let Fixture = Fixture::New("dry");

	let Store = Fixture.Store();

	Seed(&Store);

	let Err(Why) = Maintain::Mine::Round(&Store, None, true) else {
		panic!("the round must be refused on an unseeded store");
	};

	assert!(Why.contains("the round is refused"), "{Why}");

	assert!(
		Why.contains("Rails_Current"),
		"the refusal names the first diagnostic: {Why}"
	);

	let Candidates = M!(Store::Candidate::Read(&Store) |> Default);

	assert!(Candidates.is_empty(), "a dry run writes no candidate");
}

#[test]
fn proposing_advances_and_is_idempotent() {
	let Fixture = Fixture::New("propose");

	let Store = Fixture.Store();

	Seed(&Store);

	let Mined = M!(Store::Mined::Read(&Store) |> Default);

	let Dry = Maintain::Mine::Propose(&Store, &Mined, &[], true)
		.expect("dry propose");

	assert_eq!(Dry, vec![String::from("motif-registerFoo")]);

	assert!(
		M!(Store::Candidate::Read(&Store) |> Default).is_empty(),
		"a dry propose writes nothing"
	);

	let First =
		Maintain::Mine::Propose(&Store, &Mined, &[], false).expect("propose");

	assert_eq!(First, vec![String::from("motif-registerFoo")]);

	let Candidates = M!(Store::Candidate::Read(&Store) |> Default);

	assert_eq!(Candidates.len(), 1, "one proposed candidate");

	assert_eq!(Candidates[0].Id, "motif-registerFoo");

	assert_eq!(Candidates[0].Subject, "registerFoo");

	assert_eq!(Candidates[0].Status, "Proposed");

	assert_eq!(Candidates[0].Gate, "Rest-facts");

	let Second = Maintain::Mine::Propose(&Store, &Mined, &Candidates, false)
		.expect("second");

	assert!(
		Second.is_empty(),
		"an already proposed motif is not proposed again"
	);
}

#[test]
fn promoting_needs_admission_and_writes_the_kind() {
	let Fixture = Fixture::New("promote");

	let Store = Fixture.Store();

	Seed(&Store);

	let Mined = M!(Store::Mined::Read(&Store) |> Default);

	let Id = Maintain::Mine::Propose(&Store, &Mined, &[], false)
		.expect("propose")
		.remove(0);

	assert!(
		Maintain::Mine::Promote(&Store, &Id).is_err(),
		"a proposed candidate is not promoted before admission"
	);

	Store::Candidate::Admit(&Store, &Id, "review", "in", "out")
		.expect("admits");

	let Text = Maintain::Mine::Promote(&Store, &Id).expect("promotes");

	assert!(Text.contains("promoted	candidate=motif-registerFoo"), "{Text}");

	assert!(Text.contains("factkind=registerFoo"), "{Text}");

	let Kinds = M!(Store::FactKind::Read(&Store) |> Default);

	let Row = Kinds
		.iter()
		.find(|Each| Each.Id == "registerFoo")
		.expect("the fact kind row is written");

	assert_eq!(Row.Callee, "registerFoo");

	assert_eq!(Row.Node, "CallExpression");

	assert_eq!(Row.Arg, "0");

	assert!(Row.Claimed, "the promoted kind is claimed");

	let Mined = M!(Store::Mined::Read(&Store) |> Default);

	assert!(
		Mined.iter().any(|Each| Each.Motif == "registerFoo" && Each.Claimed),
		"the mined motif is claimed"
	);
}

#[test]
fn ignoring_a_motif_records_a_decision_and_claims_it() {
	let Fixture = Fixture::New("ignore");

	let Store = Fixture.Store();

	Seed(&Store);

	let Text = Maintain::Mine::Ignore(&Store, "registerFoo", "not a fact kind")
		.expect("ignore");

	assert!(Text.contains("ignored	decision=Ignore-registerFoo"), "{Text}");

	let Decisions = M!(Store::Decision::Read(&Store) |> Default);

	let Row = Decisions
		.iter()
		.find(|Each| Each.Id == "Ignore-registerFoo")
		.expect("the decision is recorded");

	assert_eq!(Row.Subject, "registerFoo");

	assert_eq!(Row.Kind, "Ignore");

	assert_eq!(Row.Why, "not a fact kind");

	assert_eq!(Row.Gate, "review");

	let Mined = M!(Store::Mined::Read(&Store) |> Default);

	assert!(
		Mined.iter().any(|Each| Each.Motif == "registerFoo" && Each.Claimed),
		"the ignored motif is claimed"
	);

	assert!(
		Maintain::Mine::Ignore(&Store, "absentMotif", "why").is_err(),
		"an absent motif is refused"
	);
}

#[test]
fn triage_ignores_every_unclaimed_motif() {
	let Fixture = Fixture::New("triage");

	let Store = Fixture.Store();

	Seed(&Store);

	let Text = Maintain::Mine::Triage(&Store, "below declaration frontier")
		.expect("triage");

	assert!(Text.contains("triage\tignored=1"), "{Text}");

	let Mined = M!(Store::Mined::Read(&Store) |> Default);

	assert!(Mined.iter().all(|Each| Each.Claimed), "every motif is claimed");

	let Decisions = M!(Store::Decision::Read(&Store) |> Default);

	let Row = Decisions
		.iter()
		.find(|Each| Each.Id == "Ignore-registerFoo")
		.expect("the ignore decision is recorded");

	assert_eq!(Row.Kind, "Ignore");

	assert_eq!(Row.Why, "below declaration frontier");

	let Again = Maintain::Mine::Triage(&Store, "again").expect("second triage");

	assert!(Again.contains("triage\tignored=0"), "{Again}");
}

#[test]
fn splitting_sessions_is_deterministic() {
	let Fixture = Fixture::New("split");

	let Store = Fixture.Store();

	Store::Open::Write(&Store).expect("creates the scratch store");

	for Index in 0..6 {
		let Id = format!("session-{Index}");

		Store::Session::Ensure(&Store, &Id, "t0", "1", "Active")
			.expect("session");

		Store::Turn::Record(
			&Store,
			&Id,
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

	let First = Maintain::Mine::Split(&Store, 2, &A).expect("split A");

	let Second = Maintain::Mine::Split(&Store, 2, &B).expect("split B");

	assert_eq!(
		First.split(" out=").next(),
		Second.split(" out=").next(),
		"the same store splits the same way (same counts and digest)"
	);

	assert!(First.contains("split	train="), "{First}");

	let Train_A =
		std::fs::read_to_string(A.join("Train.jsonl")).expect("train");

	let Eval_A = std::fs::read_to_string(A.join("Eval.jsonl")).expect("eval");

	let Train_B =
		std::fs::read_to_string(B.join("Train.jsonl")).expect("train");

	let Eval_B = std::fs::read_to_string(B.join("Eval.jsonl")).expect("eval");

	assert_eq!(Train_A, Train_B, "train is identical across runs");

	assert_eq!(Eval_A, Eval_B, "eval is identical across runs");

	let Total = Train_A.lines().count() + Eval_A.lines().count();

	assert_eq!(Total, 6, "every session lands on one side");

	for Index in 0..6 {
		let Id = format!("session-{Index}");

		let In_Train = Train_A.contains(&Id);

		let In_Eval = Eval_A.contains(&Id);

		assert!(In_Train ^ In_Eval, "session `{Id}` is on exactly one side");
	}

	assert!(
		Maintain::Mine::Split(&Store, 0, &A).is_err(),
		"a zero split is refused"
	);

	let Evaluated = Maintain::Mine::Eval(&A).expect("evaluates the split");

	assert!(Evaluated.contains("eval	sessions="), "{Evaluated}");

	assert!(Evaluated.contains("chain=ok"), "{Evaluated}");
}
