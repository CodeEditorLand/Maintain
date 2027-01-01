//! # Test::Static::Cases::a_dry_run_refuses_a_store_that_fails_its_checks: Assert a dry round over a store failing its checks is refused, names the first diagnostic and writes no candidate.

/// Assert a dry round over a store failing its checks is refused, names the
/// first diagnostic and writes no candidate.
#[test]
fn A_Dry_Run_Refuses_A_Store_That_Fails_Its_Checks() {

	let Fixture = Fixture::New("dry");

	let Store = Fixture.Store();

	Seed(&Store);

	let Err(Why) = ::Mine::Round::Fn(&Store, None, true) else {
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

use crate::Support::{Fixture::SupportFixtureRow as Fixture, Seed::Fn as Seed};
