//! # Test::TestImpact::Selection::Full_And_Release_Run_Complete_Suites_Without_Caching: Full and release plans run complete suites without caching.

/// Full and release plans run complete suites without caching.
#[test]
fn Full_And_Release_Run_Complete_Suites_Without_Caching() {
	let _Serial = Serial::Fn();

	let Temp = Temp("full");

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/package.json",
		"{\"devDependencies\":{\"vitest\":\"5.1.2\"}}\n",
	);

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	for Plan_Request in [
		Request::default(),
		Request { Release: true, ..Request::default() },
		Request { Full: true, ..Request::default() },
	] {
		let Selected = Impact::Build(Root, &Plan_Request).expect("full plan");

		assert_eq!(Selected.Mode, Mode::Full);

		assert!(Selected.Suites.iter().any(|Each| Each.Name == "rust:full"));

		assert!(
			Selected
				.Suites
				.iter()
				.any(|Each| Each.Name == "vitest-full:Element/Common")
		);

		assert!(
			Selected
				.Suites
				.iter()
				.any(|Each| Each.Name == "ts-project:Element/Common")
		);
	}

	let Full = Impact::Build(Root, &Request::default()).expect("full plan");

	let Project = Full
		.Suites
		.iter()
		.find(|Each| Each.Name == "ts-project:Element/Common")
		.expect("project suite")
		.clone();

	assert!(Impact::Record(Root, &Project, false));

	assert!(Impact::Cached(Root, &Project, false));

	let Calls = std::cell::Cell::new(0usize);

	let Outcome = Impact::Run_With(Root, &Full, false, false, |_| {
		Calls.set(Calls.get() + 1);

		Ok(())
	})
	.expect("full run");

	assert_eq!(Outcome.Selected, Full.Suites.len());

	assert_eq!(Outcome.Passed, Full.Suites.len());

	assert_eq!(Outcome.Cached, 0);

	assert_eq!(Calls.get(), Full.Suites.len());
}

use LibraryMaintain::Test::Impact::{self, Mode, Request};

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
