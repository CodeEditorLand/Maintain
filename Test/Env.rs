//! The Maintain environment: the miner round and its gate over the assembly port.
//!
//! A scratch store with one mined motif; the gate refuses a store that fails
//! its checks (and names the first diagnostics), and the proposal helper
//! advances the frontier without repeating itself.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

use std::path::{Path, PathBuf};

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

	Store::Capability::Write(Store, &Store::Capability::Defaults()).expect("capabilities");

	Store::Composition::Write(Store, &Store::Composition::Defaults()).expect("compositions");

	Store::Selection::Write(Store, &Store::Selection::Defaults()).expect("selections");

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

	let Candidates = Store::Candidate::Read(&Store).unwrap_or_default();

	assert!(Candidates.is_empty(), "a dry run writes no candidate");
}

#[test]
fn proposing_advances_and_is_idempotent() {
	let Fixture = Fixture::New("propose");

	let Store = Fixture.Store();

	Seed(&Store);

	let Mined = Store::Mined::Read(&Store).unwrap_or_default();

	let Dry = Maintain::Mine::Propose(&Store, &Mined, &[], true).expect("dry propose");

	assert_eq!(Dry, vec![String::from("motif-registerFoo")]);

	assert!(
		Store::Candidate::Read(&Store).unwrap_or_default().is_empty(),
		"a dry propose writes nothing"
	);

	let First = Maintain::Mine::Propose(&Store, &Mined, &[], false).expect("propose");

	assert_eq!(First, vec![String::from("motif-registerFoo")]);

	let Candidates = Store::Candidate::Read(&Store).unwrap_or_default();

	assert_eq!(Candidates.len(), 1, "one proposed candidate");

	assert_eq!(Candidates[0].Id, "motif-registerFoo");

	assert_eq!(Candidates[0].Subject, "registerFoo");

	assert_eq!(Candidates[0].Status, "Proposed");

	assert_eq!(Candidates[0].Gate, "Rest-facts");

	let Second =
		Maintain::Mine::Propose(&Store, &Mined, &Candidates, false).expect("second");

	assert!(Second.is_empty(), "an already proposed motif is not proposed again");
}

#[test]
fn promoting_needs_admission_and_writes_the_kind() {
	let Fixture = Fixture::New("promote");

	let Store = Fixture.Store();

	Seed(&Store);

	let Mined = Store::Mined::Read(&Store).unwrap_or_default();

	let Id = Maintain::Mine::Propose(&Store, &Mined, &[], false)
		.expect("propose")
		.remove(0);

	assert!(
		Maintain::Mine::Promote(&Store, &Id).is_err(),
		"a proposed candidate is not promoted before admission"
	);

	Store::Candidate::Admit(&Store, &Id, "review", "in", "out").expect("admits");

	let Text = Maintain::Mine::Promote(&Store, &Id).expect("promotes");

	assert!(Text.contains("promoted	candidate=motif-registerFoo"), "{Text}");

	assert!(Text.contains("factkind=registerFoo"), "{Text}");

	let Kinds = Store::FactKind::Read(&Store).unwrap_or_default();

	let Row = Kinds
		.iter()
		.find(|Each| Each.Id == "registerFoo")
		.expect("the fact kind row is written");

	assert_eq!(Row.Callee, "registerFoo");

	assert_eq!(Row.Node, "CallExpression");

	assert_eq!(Row.Arg, "0");

	assert!(Row.Claimed, "the promoted kind is claimed");

	let Mined = Store::Mined::Read(&Store).unwrap_or_default();

	assert!(
		Mined.iter().any(|Each| Each.Motif == "registerFoo" && Each.Claimed),
		"the mined motif is claimed"
	);
}
