//! # Test::Static::Cases::proposing_advances_and_is_idempotent: Assert `Propose` writes one `Proposed` candidate once, writes nothing on a dry run and returns empty on a repeat.

use crate::Support::Fixture::Struct as Fixture;
use crate::Support::Seed::Fn as Seed;

/// Assert `Propose` writes one `Proposed` candidate once, writes nothing on a
/// dry run and returns empty on a repeat.
#[test]
fn Fn() {
	let Fixture = Fixture::New("propose");

	let Store = Fixture.Store();

	Seed(&Store);

	let Mined = M!(Store::Knowledge::Mined::Read(&Store) |> Default);

	assert_eq!(
		LibraryMaintain::Mine::Propose::Fn(&Store, &Mined, &[], true)
			.expect("dry propose"),
		vec![String::from("motif-registerFoo")]
	);

	assert!(
		M!(Store::Knowledge::Candidate::Read(&Store) |> Default).is_empty(),
		"a dry propose writes nothing"
	);

	assert_eq!(
		LibraryMaintain::Mine::Propose::Fn(&Store, &Mined, &[], false)
			.expect("propose"),
		vec![String::from("motif-registerFoo")]
	);

	let Candidates = M!(Store::Knowledge::Candidate::Read(&Store) |> Default);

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
