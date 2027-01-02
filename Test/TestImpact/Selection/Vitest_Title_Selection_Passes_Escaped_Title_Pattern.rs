//! # Test::TestImpact::Selection::Vitest_Title_Selection_Passes_Escaped_Title_Pattern: Vitest title selection passes an escaped title pattern.

/// Vitest title selection passes an escaped title pattern.
#[test]
fn Vitest_Title_Selection_Passes_Escaped_Title_Pattern() {
	let _Serial = Serial::Fn();

	let Pattern = Run::Title_Pattern(&[
		String::from(
			"two restarts leave no stale handles, providers or terminal owners",
		),
		String::from("exact (title) [x] + a.b?"),
	]);

	assert_eq!(
		Pattern,
		"two restarts leave no stale handles, providers or terminal owners|exact \\(title\\) \\[x\\] \\+ a\\.b\\?"
	);

	let Args = Run::Vitest_Arguments(
		"Element/Common",
		"Element/Common/tests/SessionScope.test.ts",
		&[String::from(
			"two restarts leave no stale handles, providers or terminal owners",
		)],
	);

	assert_eq!(
		Args.join(" "),
		"exec vitest run tests/SessionScope.test.ts --testNamePattern two restarts leave no stale handles, providers or terminal owners"
	);

	assert_eq!(
		Run::Vitest_Arguments("Element/Common", "", &[]).join(" "),
		"exec vitest run"
	);

	let Temp = Temp("titles");

	Write_Manifests(&Temp);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/tests/SessionScope.test.ts",
		"// fixture\n",
	);

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	let Root = &Temp.Root;

	let Plan = Impact::Build(
		Root,
		&Request {
			Changed_Files: Some(vec![String::from(
				"Element/Common/tests/SessionScope.test.ts",
			)]),

			..Request::default()
		},
	)
	.expect("title plan");

	let Suite = Plan
		.Suites
		.iter()
		.find(|Each| {
			Each.Name == "vitest:Element/Common/tests/SessionScope.test.ts"
		})
		.expect("SessionScope suite");

	assert!(Suite.Filters.iter().any(|Each| {
		Each == "two restarts leave no stale handles, providers or terminal owners"
	}));

	let Args =
		Run::Vitest_Arguments(&Suite.Package, &Suite.Path, &Suite.Filters);

	assert!(Args.iter().any(|Each| Each == "--testNamePattern"));

	assert!(Args.last().is_some_and(|Each| {
		Each.contains(
			"two restarts leave no stale handles, providers or terminal owners",
		)
	}));
}

use LibraryMaintain::Test::Impact::{self, Plan, Request, Suite};
use LibraryMaintain::Test::Run;

use TestSupport::{Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::Write_Manifests::Fn as Write_Manifests;
