//! # Test::Static::Cases::ignoring_a_motif_records_a_decision_and_claims_it: Assert `Ignore` records the `Ignore` decision, claims the motif and refuses an absent motif.

/// Assert `Ignore` records the `Ignore` decision, claims the motif and
/// refuses an absent motif.
#[test]
fn Ignoring_A_Motif_Records_A_Decision_And_Claims_It() {

	let Fixture = Fixture::New("ignore");

	let Store = Fixture.Store();

	Seed(&Store);

	let Text = ::Mine::Ignore::Fn(
		&Store,

		"registerFoo",

		"not a fact kind",
	)
	.expect("ignore");

	assert!(Text.contains("ignored	decision=Ignore-registerFoo"), "{Text}");

	let Decisions = M!(Store::Workflow::Decision::Read(&Store) |> Default);

	let Row = Decisions
		.iter()
		.find(|Each| Each.ID == "Ignore-registerFoo")
		.expect("the decision is recorded");

	assert_eq!(Row.Subject, "registerFoo");

	assert_eq!(Row.Kind, "Ignore");

	assert_eq!(Row.Why, "not a fact kind");

	assert_eq!(Row.Gate, "review");

	assert!(
		M!(Store::Knowledge::Mined::Read(&Store) |> Default)
			.iter()
			.any(|Each| Each.Motif == "registerFoo" && Each.Claimed),

		"the ignored motif is claimed"
	);

	assert!(
		::Mine::Ignore::Fn(&Store, "absentMotif", "why")
			.is_err(),

		"an absent motif is refused"
	);
}

use crate::Support::{Fixture::SupportFixtureRow as Fixture, Seed::Fn as Seed};
