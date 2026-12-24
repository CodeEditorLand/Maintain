//! # Test::Static::Cases::triage_ignores_every_unclaimed_motif: Assert `Triage` ignores every unclaimed motif once and reports `ignored=0` on a second run.

use crate::Support::Fixture::Struct as Fixture;
use crate::Support::Seed::Fn as Seed;

/// Assert `Triage` ignores every unclaimed motif once and reports `ignored=0`
/// on a second run.
#[test]
fn Fn() {
	let Fixture = Fixture::New("triage");

	let Store = Fixture.Store();

	Seed(&Store);

	let Text =
		LibraryMaintain::Mine::Triage::Fn(&Store, "below declaration frontier")
			.expect("triage");

	assert!(Text.contains("triage\tignored=1"), "{Text}");

	assert!(
		M!(Store::Knowledge::Mined::Read(&Store) |> Default)
			.iter()
			.all(|Each| Each.Claimed),
		"every motif is claimed"
	);

	let Decisions = M!(Store::Workflow::Decision::Read(&Store) |> Default);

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
