//! # Test::Static::Cases::promoting_needs_admission_and_writes_the_kind: Assert `Promote` refuses an unadmitted candidate, then writes the claimed `FactKind` row and claims the motif after admission.

use crate::Support::Fixture::Struct as Fixture;
use crate::Support::Seed::Fn as Seed;

/// Assert `Promote` refuses an unadmitted candidate, then writes the claimed
/// `FactKind` row and claims the motif after admission.
#[test]
fn Fn() {
	let Fixture = Fixture::New("promote");

	let Store = Fixture.Store();

	Seed(&Store);

	let Mined = M!(Store::Knowledge::Mined::Read(&Store) |> Default);

	let ID = LibraryMaintain::Mine::Propose::Fn(&Store, &Mined, &[], false)
		.expect("propose")
		.remove(0);

	assert!(
		LibraryMaintain::Mine::Promote::Fn(&Store, &ID).is_err(),
		"a proposed candidate is not promoted before admission"
	);

	Store::Knowledge::Candidate::Admit::Fn(&Store, &ID, "review", "in", "out")
		.expect("admits");

	let Text =
		LibraryMaintain::Mine::Promote::Fn(&Store, &ID).expect("promotes");

	assert!(Text.contains("promoted	candidate=motif-registerFoo"), "{Text}");

	assert!(Text.contains("factkind=registerFoo"), "{Text}");

	let Kinds = M!(Store::Knowledge::FactKind::Read(&Store) |> Default);

	let Row = Kinds
		.iter()
		.find(|Each| Each.ID == "registerFoo")
		.expect("the fact kind row is written");

	assert_eq!(Row.Callee, "registerFoo");

	assert_eq!(Row.Node, "CallExpression");

	assert_eq!(Row.Arg, "0");

	assert!(Row.Claimed, "the promoted kind is claimed");

	assert!(
		M!(Store::Knowledge::Mined::Read(&Store) |> Default)
			.iter()
			.any(|Each| Each.Motif == "registerFoo" && Each.Claimed),
		"the mined motif is claimed"
	);
}
