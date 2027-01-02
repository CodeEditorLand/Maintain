//! # Test::TestImpact::Selection::Selects_Only_Affected_Rust_Vitest_TypeScript_And_Negative_Controls: Only affected Rust, vitest and TypeScript suites plus negative controls are selected.

/// Only affected Rust, vitest and TypeScript suites plus negative controls are selected.
#[test]
fn Selects_Only_Affected_Rust_Vitest_TypeScript_And_Negative_Controls() {
	let _Serial = Serial::Fn();

	let Temp = Temp("select");

	Write_Manifests(&Temp);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Maintain/Test/Validate.rs",
		"// fixture\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/tests/SessionScope.test.ts",
		"// fixture\n",
	);

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/package.json",
		"{\"devDependencies\":{\"vitest\":\"5.1.2\"}}\n",
	);

	let Root = &Temp.Root;

	let Unchanged = Impact::Build(
		Root,
		&Request { Changed_Files: Some(Vec::new()), ..Request::default() },
	)
	.expect("unchanged plan");

	assert_eq!(Unchanged.Mode, Mode::Unchanged);

	assert!(Unchanged.Suites.is_empty());

	assert_eq!(Unchanged.To_JSON()["schema"], "Land.TestImpact/1");

	let Rust = Impact::Build(
		Root,
		&Request {
			Changed_Files: Some(vec![String::from(
				"Element/Maintain/Test/Validate.rs",
			)]),

			..Request::default()
		},
	)
	.expect("rust plan");

	assert_eq!(Rust.Mode, Mode::Selected);

	let Suite = Rust
		.Suites
		.iter()
		.find(|Each| Each.Name == "rust:Maintain:Validate")
		.expect("Validate suite");

	assert_eq!(Suite.Kind, Kind::Rust);

	assert_eq!(Suite.Package, "Element/Maintain");

	assert_eq!(Suite.Target, "Validate");

	assert!(Suite.Negative_Controls);

	assert!(Suite.Filters.iter().any(|Each| {
		Each == "ownership_flags_declared_checked_in_output_missing_on_disk"
	}));

	let Lib = Impact::Build(
		Root,
		&Request {
			Changed_Files: Some(vec![String::from(
				"Element/Maintain/Configuration/Source/Ownership/Contract.rs",
			)]),

			..Request::default()
		},
	)
	.expect("lib plan");

	let Suite = Lib
		.Suites
		.iter()
		.find(|Each| {
			Each.Name
				== "rust-lib:Maintain:Element/Maintain/Configuration/Source/Ownership/Tests.rs"
		})
		.expect("Ownership library suite");

	assert_eq!(Suite.Target, "");

	assert!(Suite.Negative_Controls);

	assert!(
		Suite
			.Filters
			.iter()
			.any(|Each| { Each == "Check_Refuses_Artifact_Without_Producer" })
	);

	let Web = Impact::Build(
		Root,
		&Request {
			Changed_Files: Some(vec![String::from(
				"Element/Common/tests/SessionScope.test.ts",
			)]),

			..Request::default()
		},
	)
	.expect("web plan");

	assert_eq!(Web.Mode, Mode::Selected);

	let Vitest = Web
		.Suites
		.iter()
		.find(|Each| {
			Each.Name == "vitest:Element/Common/tests/SessionScope.test.ts"
		})
		.expect("SessionScope suite");

	assert_eq!(Vitest.Package, "Element/Common");

	assert!(Vitest.Negative_Controls);

	assert!(Vitest.Filters.iter().any(|Each| {
		Each == "two restarts leave no stale handles, providers or terminal owners"
	}));

	assert!(Web.Suites.iter().any(|Each| {
		Each.Name == "ts:Element/Common/tests/SessionScope.test.ts"
			&& Each.Kind == Kind::TypeScript
	}));

	let Fallback = Impact::Build(
		Root,
		&Request {
			Changed_Files: Some(vec![String::from("Unmapped/Probe.bin")]),

			..Request::default()
		},
	)
	.expect("fallback plan");

	assert_eq!(Fallback.Mode, Mode::Full);

	assert!(Fallback.Unmapped.iter().any(|Each| Each == "Unmapped/Probe.bin"));

	assert!(Fallback.Suites.iter().any(|Each| Each.Name == "rust:full"));

	let Owner = Impact::Build(
		Root,
		&Request {
			Changed_Files: Some(Vec::new()),

			Owners: vec![String::from("Common")],

			..Request::default()
		},
	)
	.expect("owner plan");

	assert_eq!(Owner.Mode, Mode::Selected);

	assert!(
		Owner
			.Suites
			.iter()
			.any(|Each| Each.Name == "ts-project:Element/Common")
	);

	assert!(Owner.Suites.iter().any(|Each| Each.Kind == Kind::Vitest));
}

use LibraryMaintain::Test::Impact::{self, Kind, Mode, Request, Suite};

use TestSupport::{Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::Write_Manifests::Fn as Write_Manifests;
