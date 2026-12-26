//! # Test::Static::Cases::splitting_sessions_is_deterministic: Assert `Split` is deterministic across runs, puts each session on one side, refuses zero units and `Eval` reports `chain=ok`.

/// Assert `Split` is deterministic across runs, puts each session on one side,
/// refuses zero units and `Eval` reports `chain=ok`.
#[test]
fn Fn() {

	let Fixture = Fixture::New("split");

	let Store = Fixture.Store();

	Tabular::Storage::Open::Access::Write::Fn(&Store)
		.expect("creates the scratch store");

	for Index in 0..6 {
		let ID = format!("session-{Index}");

		Store::Knowledge::Session::Ensure::Fn(&Store, &ID, "t0", "1", "Active")
			.expect("session");

		Store::Knowledge::Turn::Record::Fn(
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

use crate::Support::Fixture::Struct as Fixture;
