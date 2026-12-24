//! # Test::Static::Cases::a_dry_run_refuses_a_store_that_fails_its_checks: Assert a dry round over a store failing its checks is refused, names the first diagnostic and writes no candidate.

/// Assert a dry round over a store failing its checks is refused, names the
/// first diagnostic and writes no candidate.
#[test]
fn Fn() {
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
		M!(Store::Knowledge::Candidate::Read(&Store) |> Default).is_empty(),
		"a dry run writes no candidate"
	);
}

use crate::Support::Fixture::Struct as Fixture;
use crate::Support::Seed::Fn as Seed;
