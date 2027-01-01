//! # TestImpact: incremental test selection and cached pass outcomes
//!
//! ## Contract
//!
//! - `Test::Impact::Build` on a scratch Land root selects only affected Rust
//!   integration/library test anchors, vitest suites and TypeScript script
//!   checks through `Validate::Select`; unchanged input returns
//!   `Mode::Unchanged` with no suite; an unmapped changed file falls back to
//!   the complete suite (`Mode::Full`); an owner request selects the owned
//!   vitest suites and TypeScript project; every matrix negative control is
//!   flagged `Negative_Controls`.
//! - `Test::Impact::Cached` / `Record` reuse the shared `Validate::Incremental`
//!   stage cache under namespace `maintain-test`: a recorded pass is cached for
//!   the exact input, owner, test and configuration digests; changing the test
//!   file, another file in the owner tree, the suite filters or the check mode
//!   invalidates it.
//! - `Test::Impact::Run_With` never caches a failing outcome, re-runs after a
//!   failure or an input change, skips only a verified cached pass, always
//!   executes a negative control without consulting the cache, and always
//!   executes an uncacheable suite.
//! - Full and release plans select the complete Rust, vitest and TypeScript
//!   suites and never reuse or record the outcome cache.
//! - `Validate::Incremental::{Run_Outcome,Outcomes,Content_Digest}` is the one
//!   shared outcome owner: Validate, Gate and Test pass outcomes appear in one
//!   ledger view, a pass is reused on identical identity, a changed input
//!   invalidates it, and a failed outcome is never recorded and always reruns.
//! - `Test::Shard::Run` delegates unchanged and dry-run plans to `Test::Impact`
//!   and keeps shard partition grouping deterministic and memory-bounded.
//! - `Test::Impact::Emit_Metrics` persists the unified performance metrics
//!   report (`Performance::Metrics::Read_Report`) with `Verification`
//!   test/shard counts, shared `Outcomes` ledger counts, test
//!   selection/execution and Full/Release flags; failed runs persist failure
//!   telemetry and an unchanged plan leaves the stored report untouched.
//! - `MUST` use temporary directories only and serialize environment mutation
//!   through one guard that restores every variable.
//!
//! ## Limits
//!
//! - The injected runner proves selection and cache behavior without spawning
//!   cargo, pnpm or tsrs; the real runners are exercised by the deferred
//!   verification phase.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};

use LibraryMaintain::{
	Test::{
		Impact::{self, Kind, Mode, Plan, Request, Suite, Summary},
		Run,
	},
	Validate::Incremental,
};

const MANIFEST: &str = "[package]\nname = \"Maintain\"\nversion = \"0.0.0\"\n\n[[test]]\nname = \"Validate\"\npath = \"Test/Validate.rs\"\n";

fn Temp(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	static NEXT: AtomicUsize = AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-test-impact",
		&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	);

	std::fs::create_dir_all(Temp.Root.join("Target"))
		.expect("create temporary root");

	Temp
}
fn Write_Manifests(Temp: &TestSupport::Scratch::Temp::Guard) {
	Scratch::Write::Fn(&Temp.Root, "Element/Maintain/Cargo.toml", MANIFEST);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Maintain/CodegenContract/Cargo.toml",
		"[package]\nname = \"CodegenContract\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Maintain/Generator/Cargo.toml",
		"[package]\nname = \"Generator\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Maintain/Scenario/Cargo.toml",
		"[package]\nname = \"Scenario\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Cargo.toml",
		"[package]\nname = \"Common\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Mountain/Cargo.toml",
		"[package]\nname = \"Mountain\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Substrate/Hosted/Cargo.toml",
		"[package]\nname = \"Hosted\"\nversion = \"0.0.0\"\n",
	);
}

fn TypeScript_Suite(Name: &str, Path: &str) -> Suite {
	Suite {
		Kind: Kind::TypeScript,

		Name: Name.to_string(),

		Path: Path.to_string(),

		Package: String::from("Element/Common"),

		Package_Name: String::new(),

		Target: String::new(),

		Filters: Vec::new(),

		Negative_Controls: false,

		Reasons: Vec::new(),
	}
}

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

#[test]
fn Cached_Pass_Is_Reused_And_Input_Owner_Test_Digest_Changes_Invalidate() {
	let _Serial = Serial::Fn();

	let Temp = Temp("cache");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Clock.ts",
		"export const clock = 1;\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Other.ts",
		"export const other = 1;\n",
	);

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",
		"Element/Common/Source/Clock.ts",
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	let Entries = Hosted::Stage::Cache::Manager_Of(Root).Entries();

	assert!(Entries.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	// Test/input file change invalidates the cached pass.
	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Clock.ts",
		"export const clock = 2;\n",
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	// Owner tree change invalidates the cached pass.
	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Other.ts",
		"export const other = 2;\n",
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	// Test digest change (filters) invalidates the cached pass.
	let Filtered =
		Suite { Filters: vec![String::from("extra title")], ..Suite.clone() };

	assert!(!Impact::Cached(Root, &Filtered, false));

	// Configuration change (check mode) invalidates the cached pass.
	assert!(!Impact::Cached(Root, &Suite, true));
}

#[test]
fn Failed_Outcome_Is_Never_Cached_And_Negative_Controls_Always_Run() {
	let _Serial = Serial::Fn();

	let Temp = Temp("failed");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Clock.ts",
		"export const clock = 1;\n",
	);

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",
		"Element/Common/Source/Clock.ts",
	);

	let Selected = Plan {
		Mode: Mode::Selected,

		Changed: vec![Suite.Path.clone()],

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),
		Impact: Default::default(),
	};

	let Calls = std::cell::Cell::new(0usize);

	let Failed = Impact::Run_With(
		Root,
		&Selected,
		false,
		false,
		|_| -> Result<(), String> {
			Calls.set(Calls.get() + 1);

			Err(String::from("boom"))
		},
	);

	assert_eq!(Failed.expect_err("failed run"), "boom");

	assert_eq!(Calls.get(), 1);

	assert!(!Impact::Cached(Root, &Suite, false));

	let Passed = Impact::Run_With(Root, &Selected, false, false, |_| {
		Calls.set(Calls.get() + 1);

		Ok(())
	})
	.expect("passing run");

	assert_eq!(
		Passed,
		Summary { Selected: 1, Passed: 1, Cached: 0, Failed: 0 }
	);

	assert_eq!(Calls.get(), 2);

	assert!(Impact::Cached(Root, &Suite, false));

	let Reused = Impact::Run_With(Root, &Selected, false, false, |_| {
		Calls.set(Calls.get() + 1);

		Ok(())
	})
	.expect("cached run");

	assert_eq!(
		Reused,
		Summary { Selected: 1, Passed: 0, Cached: 1, Failed: 0 }
	);

	assert_eq!(Calls.get(), 2);

	// An input change invalidates the cached pass and reruns the suite.
	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Clock.ts",
		"export const clock = 3;\n",
	);

	let Again = Impact::Run_With(Root, &Selected, false, false, |_| {
		Calls.set(Calls.get() + 1);

		Ok(())
	})
	.expect("invalidated run");

	assert_eq!(Again, Summary { Selected: 1, Passed: 1, Cached: 0, Failed: 0 });

	assert_eq!(Calls.get(), 3);

	// Negative controls always run, even when a pass marker exists.
	let Control = Suite {
		Name: String::from("ts-negative"),

		Negative_Controls: true,

		..Suite.clone()
	};

	assert!(Impact::Record(Root, &Control, false));

	assert!(Impact::Cached(Root, &Control, false));

	let Control_Plan = Plan {
		Mode: Mode::Selected,

		Changed: vec![Control.Path.clone()],

		Unmapped: Vec::new(),

		Suites: vec![Control.clone()],

		Notes: Vec::new(),
		Impact: Default::default(),
	};

	let Control_Run =
		Impact::Run_With(Root, &Control_Plan, false, false, |_| {
			Calls.set(Calls.get() + 1);

			Ok(())
		})
		.expect("negative control run");

	assert_eq!(
		Control_Run,
		Summary { Selected: 1, Passed: 1, Cached: 0, Failed: 0 }
	);

	assert_eq!(Calls.get(), 4);

	// An uncacheable (missing input) suite always runs and is never recorded.
	let Missing = TypeScript_Suite(
		"ts:Element/Common/Source/Missing.ts",
		"Element/Common/Source/Missing.ts",
	);

	assert!(!Impact::Cached(Root, &Missing, false));

	assert!(!Impact::Record(Root, &Missing, false));

	let Missing_Plan = Plan {
		Mode: Mode::Selected,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: vec![Missing],

		Notes: Vec::new(),
		Impact: Default::default(),
	};

	let Missing_Run =
		Impact::Run_With(Root, &Missing_Plan, false, false, |_| {
			Calls.set(Calls.get() + 1);

			Ok(())
		})
		.expect("uncacheable run");

	assert_eq!(
		Missing_Run,
		Summary { Selected: 1, Passed: 1, Cached: 0, Failed: 0 }
	);

	assert_eq!(Calls.get(), 5);
}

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

#[test]
fn Typecheck_Cache_Invalidates_On_Script_And_Tsconfig_Change() {

	let _Serial = Serial::Fn();

	let Temp = Temp("typecheck");

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Common/tsconfig.json",

		"{\"compilerOptions\":{}}\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Common/Source/Clock.ts",

		"export const clock = 1;\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Common/Source/Other.ts",

		"export const other = 1;\n",
	);

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let File = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",

		"Element/Common/Source/Clock.ts",
	);

	assert!(!Impact::Cached(Root, &File, false));

	assert!(Impact::Record(Root, &File, false));

	assert!(Impact::Cached(Root, &File, false));

	// tsconfig project digest change invalidates the cached typecheck.
	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Common/tsconfig.json",

		"{\"compilerOptions\":{\"strict\":true}}\n",
	);

	assert!(!Impact::Cached(Root, &File, false));

	assert!(Impact::Record(Root, &File, false));

	assert!(Impact::Cached(Root, &File, false));

	// Script file change invalidates the cached typecheck.
	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Common/Source/Clock.ts",

		"export const clock = 2;\n",
	);

	assert!(!Impact::Cached(Root, &File, false));

	assert!(Impact::Record(Root, &File, false));

	assert!(Impact::Cached(Root, &File, false));

	// Another file in the owner tree invalidates through the owner digest.
	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Common/Source/Other.ts",

		"export const other = 2;\n",
	);

	assert!(!Impact::Cached(Root, &File, false));

	assert!(Impact::Record(Root, &File, false));

	assert!(Impact::Cached(Root, &File, false));

	// Project suite: changing tsconfig invalidates it too.
	let Project =
		TypeScript_Suite("ts-project:Element/Common", "Element/Common");

	assert!(!Impact::Cached(Root, &Project, false));

	assert!(Impact::Record(Root, &Project, false));

	assert!(Impact::Cached(Root, &Project, false));

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Common/tsconfig.json",

		"{\"compilerOptions\":{\"strict\":false}}\n",
	);

	assert!(!Impact::Cached(Root, &Project, false));

	// A script under a package without tsconfig is cacheable and adding a
	// tsconfig invalidates it.
	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Other/Source/Thing.ts",

		"export const thing = 1;\n",
	);

	let Bare = Suite {
		Package: String::from("Element/Other"),

		..TypeScript_Suite(
			"ts:Element/Other/Source/Thing.ts",

			"Element/Other/Source/Thing.ts",
		)
	};

	assert!(!Impact::Cached(Root, &Bare, false));

	assert!(Impact::Record(Root, &Bare, false));

	assert!(Impact::Cached(Root, &Bare, false));

	Scratch::Write::Fn(&Temp.Root, "Element/Other/tsconfig.json", "{}\n");

	assert!(!Impact::Cached(Root, &Bare, false));
}

#[test]
fn ShardPartitionsAreDeterministicAndMemoryBounded() {

	let _Serial = Serial::Fn();

	let Suites = vec![
		Suite {
			Kind: Kind::Rust,

			Name: String::from("rust:Maintain:Validate"),

			Path: String::from("Element/Maintain/Test/Validate.rs"),

			Package: String::from("Element/Maintain"),

			Package_Name: String::from("Maintain"),

			Target: String::from("Validate"),

			Filters: Vec::new(),

			Negative_Controls: false,

			Reasons: Vec::new(),
		},

		Suite {
			Kind: Kind::Rust,

			Name: String::from("rust:Maintain:Gate"),

			Path: String::from("Element/Maintain/Test/Gate.rs"),

			Package: String::from("Element/Maintain"),

			Package_Name: String::from("Maintain"),

			Target: String::from("Gate"),

			Filters: Vec::new(),

			Negative_Controls: false,

			Reasons: Vec::new(),
		},

		Suite {
			Kind: Kind::Vitest,

			Name: String::from(
				"vitest:Element/Common/tests/SessionScope.test.ts",
			),

			Path: String::from("Element/Common/tests/SessionScope.test.ts"),

			Package: String::from("Element/Common"),

			Package_Name: String::new(),

			Target: String::new(),

			Filters: Vec::new(),

			Negative_Controls: false,

			Reasons: Vec::new(),
		},
	];

	let Plan = Plan {
		Mode: Mode::Selected,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites,

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let First = LibraryMaintain::Test::Shard::Groups(&Plan);

	let Second = LibraryMaintain::Test::Shard::Groups(&Plan);

	assert_eq!(First, Second);

	let Names: Vec<String> = First
		.iter()
		.flat_map(|(_, Members)| Members.iter().map(|Each| Each.Name.clone()))
		.collect();

	assert_eq!(Names.len(), 3);

	assert!(Names.iter().any(|Each| Each == "rust:Maintain:Validate"));

	assert!(Names.iter().any(|Each| Each == "rust:Maintain:Gate"));

	assert!(Names.iter().any(|Each| {
		Each == "vitest:Element/Common/tests/SessionScope.test.ts"
	}));

	let Two_Gib = Hosted::Execution::Worker::Resources {
		Parallelism: 16,

		Available_Memory_Bytes: Some(2 * 1024 * 1024 * 1024),
	};

	assert_eq!(LibraryMaintain::Test::Shard::Resolve(Two_Gib, None), 1);

	let Eight_Gib = Hosted::Execution::Worker::Resources {
		Parallelism: 16,

		Available_Memory_Bytes: Some(8 * 1024 * 1024 * 1024),
	};

	assert_eq!(LibraryMaintain::Test::Shard::Resolve(Eight_Gib, None), 4);

	assert_eq!(LibraryMaintain::Test::Shard::Resolve(Eight_Gib, Some(2)), 2);

	assert!(LibraryMaintain::Test::Shard::Workers() >= 1);
}

#[test]
fn ShardCacheOutcomesInvalidateWithTestAndOwnerChanges() {

	let _Serial = Serial::Fn();

	let Temp = Temp("shard-cache");

	Write_Manifests(&Temp);

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Maintain/Test/Validate.rs",

		"// fixture one\n",
	);

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = Suite {
		Kind: Kind::Rust,

		Name: String::from("rust:Maintain:Validate"),

		Path: String::from("Element/Maintain/Test/Validate.rs"),

		Package: String::from("Element/Maintain"),

		Package_Name: String::from("Maintain"),

		Target: String::from("Validate"),

		Filters: Vec::new(),

		Negative_Controls: false,

		Reasons: Vec::new(),
	};

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Maintain/Test/Validate.rs",

		"// fixture two\n",
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Maintain/Test/Other.rs",

		"// owner tree change\n",
	);

	assert!(!Impact::Cached(Root, &Suite, false));
}

#[test]
fn Shared_Outcome_Cache_Ledger_Spans_Validate_Gate_Test_And_Invalidates() {

	let _Serial = Serial::Fn();

	let Temp = Temp("shared-ledger");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Common/Source/Clock.ts",

		"export const clock = 1;\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Common/Source/Other.ts",

		"export const other = 1;\n",
	);

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Input_Path = "Element/Common/Source/Clock.ts";

	let Build_Identity = |Stage: &str,

	                      Name: &str|
	 -> Hosted::Stage::Cache::Identity {
		let Row = Incremental::Content_Digest(Root, "shared input", Input_Path)
			.expect("input row");

		let Owner_Row =
			Incremental::Content_Digest(Root, "shared owner", "Element/Common")
				.expect("owner row");

		let Input = Hosted::Stage::Digest_Parts(&[
			Stage,

			Name,

			Row.Kind.as_str(),

			Row.SHA256.as_str(),
		]);

		let Owner = Hosted::Stage::Digest_Parts(&[
			Owner_Row.Kind.as_str(),

			Owner_Row.SHA256.as_str(),
		]);

		let Generator =
			Hosted::Stage::Digest_Parts(&["shared-test", Stage, Name]);

		let Configuration = Incremental::Configuration_Digest(
			Stage,

			Name,

			&[("mode", "shared")],
		);

		Incremental::Identity_From_Digests(
			&Incremental::Namespace_Of(Stage),

			Stage,

			Name,

			&Input,

			&Owner,

			&Generator,

			&Configuration,
		)
		.expect("shared identity")
	};

	let Gate = Build_Identity(Incremental::Stage_Gate, "SharedGateCheck");

	let Validate =
		Build_Identity(Incremental::Stage_Validate, "shared-validator");

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",

		"Element/Common/Source/Clock.ts",
	);

	let Test = Impact::Identity(Root, &Suite, false).expect("test identity");

	let Calls = std::cell::Cell::new(0usize);

	let Gate_First = Incremental::Run_Outcome(
		Root,

		Incremental::Stage_Gate,

		"SharedGateCheck",

		Some(&Gate),

		true,

		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(Gate_First.Recorded);

	assert!(matches!(Gate_First.Cache, Hosted::Stage::Cache_Status::Miss));

	assert_eq!(Calls.get(), 1);

	let Gate_Second = Incremental::Run_Outcome(
		Root,

		Incremental::Stage_Gate,

		"SharedGateCheck",

		Some(&Gate),

		true,

		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(matches!(Gate_Second.Cache, Hosted::Stage::Cache_Status::Hit));

	assert!(!Gate_Second.Recorded);

	assert_eq!(Calls.get(), 1);

	let Validate_First = Incremental::Run_Outcome(
		Root,

		Incremental::Stage_Validate,

		"shared-validator",

		Some(&Validate),

		true,

		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(Validate_First.Recorded);

	assert_eq!(Calls.get(), 2);

	let Test_First = Incremental::Run_Outcome(
		Root,

		Impact::Stage,

		&Suite.Name,

		Some(&Test),

		true,

		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(Test_First.Recorded);

	assert_eq!(Calls.get(), 3);

	let Test_Second = Incremental::Run_Outcome(
		Root,

		Impact::Stage,

		&Suite.Name,

		Some(&Test),

		true,

		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(matches!(Test_Second.Cache, Hosted::Stage::Cache_Status::Hit));

	assert_eq!(Calls.get(), 3);

	let Rows = Incremental::Outcomes(Root);

	assert!(Rows.iter().any(|Each| {
		Each.Stage == Incremental::Stage_Gate
			&& Each.Name == "SharedGateCheck"
			&& Each.Namespace == Incremental::Namespace_Gate
			&& Each.Passed
	}));

	assert!(Rows.iter().any(|Each| {
		Each.Stage == Incremental::Stage_Validate
			&& Each.Name == "shared-validator"
			&& Each.Namespace == Incremental::Namespace_Validate
			&& Each.Passed
	}));

	assert!(Rows.iter().any(|Each| {
		Each.Stage == Impact::Stage
			&& Each.Name == Suite.Name
			&& Each.Namespace == "maintain-test"
			&& Each.Passed
	}));

	assert!(Rows.windows(2).all(|Pair| {
		(Pair[0].Stage.as_str(), Pair[0].Name.as_str())

			<= (Pair[1].Stage.as_str(), Pair[1].Name.as_str())
	}));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Foreign = Hosted::Stage::Cache::Identity::New(
		"maintain-test",

		"foreign",

		"foreign-generator",
	)
	.With_Input("foreign-input")
	.With_Configuration("foreign-config");

	let Foreign_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("derivation:Other#Output"),

		Digest: Hosted::Stage::Digest_Parts(&["other"]),
	}];

	let Foreign_Digest = Hosted::Stage::Cache::Digest_Outputs(&Foreign_Outputs);

	let Foreign_Marker = Hosted::Stage::Cache::Marker::New(
		"Other.Stage",

		&Foreign,

		&Foreign_Digest,

		Foreign_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,

		Root,

		&Foreign,

		&Foreign_Marker,
	));

	assert!(
		!Incremental::Outcomes(Root).iter().any(|Each| Each.Name == "foreign")
	);

	Scratch::Write::Fn(&Temp.Root, Input_Path, "export const clock = 2;\n");

	let Gate_Changed =
		Build_Identity(Incremental::Stage_Gate, "SharedGateCheck");

	let Gate_Invalidated = Incremental::Run_Outcome(
		Root,

		Incremental::Stage_Gate,

		"SharedGateCheck",

		Some(&Gate_Changed),

		true,

		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(matches!(
		Gate_Invalidated.Cache,

		Hosted::Stage::Cache_Status::Miss
	));

	assert!(Gate_Invalidated.Recorded);

	assert_eq!(Calls.get(), 4);

	let Gate_Hit = Incremental::Run_Outcome(
		Root,

		Incremental::Stage_Gate,

		"SharedGateCheck",

		Some(&Gate_Changed),

		true,

		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(matches!(Gate_Hit.Cache, Hosted::Stage::Cache_Status::Hit));

	assert_eq!(Calls.get(), 4);

	let Failing = Build_Identity("Maintain.Test", "shared-failing");

	let Failed = Incremental::Run_Outcome(
		Root,

		"Maintain.Test",

		"shared-failing",

		Some(&Failing),

		true,

		|| Err(String::from("boom")),
	);

	assert!(Failed.Result.is_err());

	assert!(!Failed.Recorded);

	assert!(Failed.Output_Digest.is_none());

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "shared-failing")
	);

	let Passed = Incremental::Run_Outcome(
		Root,

		"Maintain.Test",

		"shared-failing",

		Some(&Failing),

		true,

		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(Passed.Result.is_ok());

	assert!(Passed.Recorded);

	assert_eq!(Calls.get(), 5);

	let Rerun = Incremental::Run_Outcome(
		Root,

		"Maintain.Test",

		"shared-failing",

		Some(&Failing),

		true,

		|| Err(String::from("must-not-run")),
	);

	assert!(Rerun.Result.is_ok());

	assert!(matches!(Rerun.Cache, Hosted::Stage::Cache_Status::Hit));

	assert!(
		Incremental::Content_Digest(
			Root,

			"missing",

			"Element/Common/Source/Missing.ts"
		)
		.is_err()
	);
}

#[test]
fn Shard_Run_Delegates_Unchanged_And_DryRun_Without_Spawning() {

	let _Serial = Serial::Fn();

	let Root = Path::new(".");

	let Empty = Plan {
		Mode: Mode::Unchanged,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Unchanged =
		LibraryMaintain::Test::Shard::Run(Root, &Empty, false, false)
			.expect("unchanged shard run");

	assert_eq!(
		Unchanged,

		Summary { Selected: 0, Passed: 0, Cached: 0, Failed: 0 }
	);

	let Suites = vec![
		Suite {
			Kind: Kind::Rust,

			Name: String::from("rust:Maintain:Validate"),

			Path: String::from("Element/Maintain/Test/Validate.rs"),

			Package: String::from("Element/Maintain"),

			Package_Name: String::from("Maintain"),

			Target: String::from("Validate"),

			Filters: Vec::new(),

			Negative_Controls: false,

			Reasons: Vec::new(),
		},

		Suite {
			Kind: Kind::Vitest,

			Name: String::from(
				"vitest:Element/Common/tests/SessionScope.test.ts",
			),

			Path: String::from("Element/Common/tests/SessionScope.test.ts"),

			Package: String::from("Element/Common"),

			Package_Name: String::new(),

			Target: String::new(),

			Filters: vec![String::from(
				"two restarts leave no stale handles, providers or terminal owners",
			)],

			Negative_Controls: false,

			Reasons: Vec::new(),
		},
	];

	let Plan = Plan {
		Mode: Mode::Selected,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites,

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Dry = LibraryMaintain::Test::Shard::Run(Root, &Plan, false, true)
		.expect("dry-run shard run");

	assert_eq!(Dry, Summary { Selected: 2, Passed: 2, Cached: 0, Failed: 0 });
}

#[test]
fn Impact_Run_With_Records_Test_Telemetry_And_Metrics_Verification() {

	let _Serial = Serial::Fn();

	let Temp = Temp("telemetry");

	Write_Manifests(&Temp);

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Maintain/Test/Validate.rs",

		"// fixture\n",
	);

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Common/Source/Clock.ts",

		"export const clock = 1;\n",
	);

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let _Capture = Capture::Guard::Install();

	Capture::Clear::Fn();

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",

		"Element/Common/Source/Clock.ts",
	);

	let Plan = Plan {
		Mode: Mode::Selected,

		Changed: vec![Suite.Path.clone()],

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Failed = Impact::Run_With(Root, &Plan, false, false, |_| {
		Err(String::from("boom"))
	});

	assert!(Failed.is_err());

	let Records = Capture::All::Fn();

	let Failed_Row = Records
		.iter()
		.find(|Each| {
			Each.Stage == "Maintain.Test"
				&& Each.Owner.ends_with("/Test/Impact.rs")
		})
		.expect("failed telemetry");

	assert!(!Failed_Row.Success);

	assert!(!Impact::Cached(Root, &Suite, false));

	Capture::Clear::Fn();

	let Passed = Impact::Run_With(Root, &Plan, false, false, |_| Ok(()))
		.expect("passing run");

	assert_eq!(
		Passed,

		Summary { Selected: 1, Passed: 1, Cached: 0, Failed: 0 }
	);

	let Hit = Impact::Run_With(Root, &Plan, false, false, |_| Ok(()))
		.expect("cached run");

	assert_eq!(Hit, Summary { Selected: 1, Passed: 0, Cached: 1, Failed: 0 });

	let Records = Capture::All::Fn();

	let Impact_Rows: Vec<&Hosted::Stage::Record> = Records
		.iter()
		.filter(|Each| {
			Each.Stage == "Maintain.Test"
				&& Each.Owner.ends_with("/Test/Impact.rs")
		})
		.collect();

	assert_eq!(Impact_Rows.len(), 2);

	assert!(Impact_Rows.iter().any(|Each| {
		Each.Cache == Hosted::Stage::Cache_Status::Miss && Each.Success
	}));

	assert!(Impact_Rows.iter().any(|Each| {
		Each.Cache == Hosted::Stage::Cache_Status::Hit && Each.Success
	}));

	let Test_Selection =
		LibraryMaintain::Performance::Metrics::Test_Selection::From_Plan(&Plan)
			.With_Summary(&Passed);

	let Sample = LibraryMaintain::Performance::Metrics::Sample {
		Stages: Records.clone(),

		Test: Some(Test_Selection),

		Outcomes: Incremental::Outcomes(Root),

		Parallel_Lanes: Some(2),

		..Default::default()
	};

	let Report = LibraryMaintain::Performance::Metrics::Build(&Sample);

	let Verification = Report.Verification.as_ref().expect("verification row");

	assert_eq!(Verification.Test_Runs, 2);

	assert_eq!(Verification.Test_Hits, 1);

	assert_eq!(Verification.Test_Misses, 1);

	assert_eq!(Verification.Test_Failed, 0);

	assert_eq!(Verification.Outcomes_Test, 1);

	assert_eq!(Verification.Parallel_Lanes, 2);

	let Test = Verification.Test.as_ref().expect("test selection");

	assert_eq!(Test.Mode, "selected");

	assert_eq!(Test.Selected_Suites, 1);

	assert_eq!(Test.Executed, 1);

	assert_eq!(Test.Passed, 1);

	assert_eq!(Test.Cached, 0);

	assert_eq!(Test.Failed, 0);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value(
			&Report,

			"test.miss-count"
		),

		Some(1)
	);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value(
			&Report,

			"test.executed-count"
		),

		Some(1)
	);

	let Empty = LibraryMaintain::Performance::Metrics::Build(
		&LibraryMaintain::Performance::Metrics::Sample::default(),
	);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value(
			&Empty,

			"test.miss-count"
		),

		None
	);
}

#[test]
fn Emit_Metrics_Persists_Verification_Report_Outcomes_And_JSONL() {

	let _Serial = Serial::Fn();

	let Temp = Temp("emit-metrics");

	Write_Manifests(&Temp);

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Maintain/Test/Validate.rs",

		"// fixture\n",
	);

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Common/Source/Clock.ts",

		"export const clock = 1;\n",
	);

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",

		"Element/Common/Source/Clock.ts",
	);

	let Plan = Plan {
		Mode: Mode::Selected,

		Changed: vec![Suite.Path.clone()],

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	// A failed suite records failure telemetry, never caches and persists a
	// failed summary without any recorded test pass outcome.
	Hosted::Stage::Reset();

	let Failed = Impact::Run_With(Root, &Plan, false, false, |_| {
		Err(String::from("boom"))
	});

	assert!(Failed.is_err());

	let Failed_Summary =
		Summary { Selected: 1, Passed: 0, Cached: 0, Failed: 1 };

	Impact::Emit_Metrics(Root, None, &Plan, &Failed_Summary, false, None)
		.expect("persist failed metrics");

	let Failed_Report =
		LibraryMaintain::Performance::Metrics::Read_Report(Root)
			.expect("read failed report")
			.expect("stored failed report");

	let Verification =
		Failed_Report.Verification.as_ref().expect("failed verification row");

	assert_eq!(Verification.Test_Runs, 1);

	assert_eq!(Verification.Test_Failed, 1);

	assert_eq!(Verification.Outcomes_Test, 0);

	let Test = Verification.Test.as_ref().expect("failed test selection");

	assert_eq!(Test.Executed, 1);

	assert_eq!(Test.Failed, 1);

	assert_eq!(Test.Passed, 0);

	assert_eq!(Test.Cached, 0);

	// A passing run and a cached hit persist hit/miss counts, the recorded
	// shared-ledger outcome, the parallel lane bound and JSONL kinds.
	Hosted::Stage::Reset();

	let Passed = Impact::Run_With(Root, &Plan, false, false, |_| Ok(()))
		.expect("passing run");

	let Hit = Impact::Run_With(Root, &Plan, false, false, |_| Ok(()))
		.expect("cached run");

	assert_eq!(Hit, Summary { Selected: 1, Passed: 0, Cached: 1, Failed: 0 });

	Impact::Emit_Metrics(Root, None, &Plan, &Passed, false, Some(2))
		.expect("persist passing metrics");

	let Report = LibraryMaintain::Performance::Metrics::Read_Report(Root)
		.expect("read report")
		.expect("stored report");

	let Verification = Report.Verification.as_ref().expect("verification row");

	assert_eq!(Verification.Test_Runs, 2);

	assert_eq!(Verification.Test_Hits, 1);

	assert_eq!(Verification.Test_Misses, 1);

	assert_eq!(Verification.Test_Failed, 0);

	assert_eq!(Verification.Outcomes_Test, 1);

	assert_eq!(Verification.Parallel_Lanes, 2);

	let Test = Verification.Test.as_ref().expect("test selection");

	assert_eq!(Test.Mode, "selected");

	assert_eq!(Test.Selected_Suites, 1);

	assert_eq!(Test.Executed, 1);

	assert_eq!(Test.Passed, 1);

	assert_eq!(Test.Cached, 0);

	assert_eq!(Test.Failed, 0);

	assert!(!Test.Release);

	let Lines = LibraryMaintain::Performance::Metrics::Render_JSONL(&Report);

	assert!(
		Lines.lines().any(|Each| Each.contains("\"kind\":\"verification\""))
	);

	assert!(Lines.lines().any(|Each| Each.contains("\"kind\":\"test\"")));

	// Release runs persist the release/full flags and cached-zero summary.
	let Release_Summary =
		Summary { Selected: 1, Passed: 1, Cached: 0, Failed: 0 };

	Impact::Emit_Metrics(Root, None, &Plan, &Release_Summary, true, None)
		.expect("persist release metrics");

	let Release_Report =
		LibraryMaintain::Performance::Metrics::Read_Report(Root)
			.expect("read release report")
			.expect("stored release report");

	let Test = Release_Report
		.Verification
		.as_ref()
		.expect("release verification")
		.Test
		.as_ref()
		.expect("release test selection");

	assert!(Test.Release);

	assert!(Test.Full);

	assert_eq!(Test.Cached, 0);

	// An unchanged plan persists nothing and leaves the stored report intact.
	let Unchanged = Plan {
		Mode: Mode::Unchanged,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	Impact::Emit_Metrics(
		Root,

		None,

		&Unchanged,

		&Summary::default(),

		false,

		None,
	)
	.expect("unchanged metrics no-op");

	let Still = LibraryMaintain::Performance::Metrics::Read_Report(Root)
		.expect("read stored report")
		.expect("stored report preserved");

	assert!(
		Still
			.Verification
			.as_ref()
			.expect("preserved verification")
			.Test
			.as_ref()
			.expect("preserved test selection")
			.Release
	);
}

#[test]
fn Emit_Verification_Preserves_Stored_Pipeline_Row() {

	let _Serial = Serial::Fn();

	let Temp = Temp("emit-pipeline-preserve");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Pipeline = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: vec![LibraryMaintain::Build::Pipeline::Stage_Outcome {
			Stage: LibraryMaintain::Build::Pipeline::Stage::Gate,

			ID: LibraryMaintain::Build::Pipeline::Stage::Gate.ID().to_string(),

			Status: LibraryMaintain::Build::Pipeline::Status::Ran,

			Cache: Some(Hosted::Stage::Cache_Status::Uncached),

			Why: Some(Hosted::Stage::Why_Rebuilt::Cache_Disabled),

			Changed: true,

			Detail: String::from("full"),
		}],

		Passed: true,

		Bypass: true,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	LibraryMaintain::Performance::Metrics::Emit_Pipeline(Root, &Pipeline)
		.expect("emit pipeline metrics");

	LibraryMaintain::Performance::Metrics::Emit_Verification(
		Root,

		None,

		Some(LibraryMaintain::Performance::Metrics::Test_Selection::default()),

		Some(2),
	)
	.expect("emit verification metrics");

	let Report = LibraryMaintain::Performance::Metrics::Read_Report(Root)
		.expect("read metrics report")
		.expect("stored metrics report");

	let Row = Report.Pipeline.as_ref().expect("pipeline row preserved");

	assert!(Row.Bypass);

	assert_eq!(Row.Selection.as_deref(), Some("regenerate"));

	assert_eq!(Row.Stages.len(), 1);

	assert_eq!(Row.Stages[0].Stage, "gate");

	assert_eq!(Row.Stages[0].Status, "ran");

	assert_eq!(Row.Stages[0].Cache.as_deref(), Some("uncached"));

	assert_eq!(Row.Stages[0].Why.as_deref(), Some("cache-disabled"));

	assert_eq!(
		Report.Verification.as_ref().map(|Each| Each.Parallel_Lanes),

		Some(2)
	);

	let Lines = LibraryMaintain::Performance::Metrics::Render_JSONL(&Report);

	assert!(Lines.lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline\"")

			&& Each.contains("\"Bypass\":true")
	}));

	assert!(
		Lines.lines().any(|Each| Each.contains("\"kind\":\"verification\""))
	);
}

#[test]
fn Shard_Lanes_Partition_Independent_Vitest_And_TypeScript_Suites() {

	let _Serial = Serial::Fn();

	let Suite_Of = |Kind: Kind, Name: &str, Path: &str| {
		Suite {
			Kind,

			Name: Name.to_string(),

			Path: Path.to_string(),

			Package: match Kind == Kind::Rust {
				true => String::from("Element/Maintain"),

				false => String::from("Element/Common"),
			},

			Package_Name: match Kind == Kind::Rust {
				true => String::from("Maintain"),

				false => String::new(),
			},

			Target: String::new(),

			Filters: Vec::new(),

			Negative_Controls: false,

			Reasons: Vec::new(),
		}
	};

	let Plan = Plan {
		Mode: Mode::Selected,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: vec![
			Suite_Of(
				Kind::Rust,

				"rust:Maintain:Validate",

				"Element/Maintain/Test/Validate.rs",
			),

			Suite_Of(
				Kind::Vitest,

				"vitest:Element/Common/tests/A.test.ts",

				"Element/Common/tests/A.test.ts",
			),

			Suite_Of(
				Kind::Vitest,

				"vitest:Element/Common/tests/B.test.ts",

				"Element/Common/tests/B.test.ts",
			),

			Suite_Of(
				Kind::TypeScript,

				"ts:Element/Common/Source/C.ts",

				"Element/Common/Source/C.ts",
			),

			Suite_Of(
				Kind::TypeScript,

				"ts:Element/Common/Source/D.ts",

				"Element/Common/Source/D.ts",
			),

			Suite_Of(
				Kind::TypeScript,

				"ts:Element/Common/Source/E.ts",

				"Element/Common/Source/E.ts",
			),
		],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let First = LibraryMaintain::Test::Shard::Lanes(&Plan, 3);

	let Second = LibraryMaintain::Test::Shard::Lanes(&Plan, 3);

	assert_eq!(First, Second);

	assert!(First.len() <= 3);

	assert_eq!(First[0].0, "");

	assert_eq!(First[0].1.len(), 1);

	let mut Names: Vec<String> = First
		.iter()
		.flat_map(|(_, Members)| Members.iter().map(|Each| Each.Name.clone()))
		.collect();

	Names.sort();

	let mut Expected: Vec<String> =
		Plan.Suites.iter().map(|Each| Each.Name.clone()).collect();

	Expected.sort();

	assert_eq!(Names, Expected);

	for (Key, Members) in First.iter().skip(1) {
		assert!(Key.starts_with("lane:"));

		assert!(!Members.is_empty());

		assert!(Members.iter().all(|Each| Each.Kind != Kind::Rust));
	}
}

#[test]
fn Scenario_Cache_Outcomes_Integrate_With_Shared_Ledger_Metrics_And_Override_Digests()

 {

	let _Serial = Serial::Fn();

	let Temp = Temp("scenario-cache");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Scratch::Write::Fn(
		&Temp.Root,

		"CacheProbe.toml",

		"Schema = \"land.scenario-runner.scenario/1\"\nID = \"cache-probe\"\nTitle = \"Cache probe\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,

		"Element/Common/tsconfig.json",

		"{\"compilerOptions\":{}}\n",
	);

	Scratch::Write::Fn(&Temp.Root, "Override.txt", "one\n");

	let Path = Root.join("CacheProbe.toml");

	let Path_Str = Path.to_str().expect("scenario path");

	let Overrides = bbtree::unsync::BBTreeMap::new();

	Hosted::Stage::Reset();

	let First = ::Scenario::Runner::Run(Root, Path_Str, false, &Overrides)
		.expect("first scenario run");

	assert_eq!(First.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Second = ::Scenario::Runner::Run(Root, Path_Str, false, &Overrides)
		.expect("second scenario run");

	assert_eq!(Second.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Report = LibraryMaintain::Performance::Metrics::Emit_Verification(
		Root, None, None, None,
	)
	.expect("emit verification metrics");

	let Verification = Report.Verification.as_ref().expect("verification row");

	assert_eq!(Verification.Scenario_Runs, 2);

	assert_eq!(Verification.Scenario_Hits, 1);

	assert_eq!(Verification.Scenario_Misses, 1);

	assert_eq!(Verification.Scenario_Uncached, 0);

	assert_eq!(Verification.Scenario_Failed, 0);

	assert_eq!(Verification.Outcomes_Scenario, 1);

	assert_eq!(Verification.Test_Runs, 0);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value(
			&Report,

			"scenario.miss-count"
		),

		Some(1)
	);

	let mut Keyed = bbtree::unsync::BBTreeMap::new();

	Keyed.insert(String::from("input"), String::from("Override.txt"));

	let Third = ::Scenario::Runner::Run(Root, Path_Str, false, &Keyed)
		.expect("override scenario run");

	assert_eq!(Third.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Fourth = ::Scenario::Runner::Run(Root, Path_Str, false, &Keyed)
		.expect("override scenario hit");

	assert_eq!(Fourth.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	Scratch::Write::Fn(&Temp.Root, "Override.txt", "two\n");

	let Fifth = ::Scenario::Runner::Run(Root, Path_Str, false, &Keyed)
		.expect("override changed scenario run");

	assert_eq!(Fifth.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let After = LibraryMaintain::Performance::Metrics::Emit_Verification(
		Root, None, None, None,
	)
	.expect("emit metrics after override runs");

	let Verification = After.Verification.as_ref().expect("verification row");

	assert_eq!(Verification.Scenario_Runs, 5);

	assert_eq!(Verification.Scenario_Hits, 2);

	assert_eq!(Verification.Scenario_Misses, 3);

	let Pruned = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Pruned.Failed, 0);

	assert!(
		Pruned.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-test" && Each.Pruned >= 1
		})
	);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == "scenario:cache-probe"
	}));

	let Sixth = ::Scenario::Runner::Run(Root, Path_Str, false, &Overrides)
		.expect("post-prune scenario run");

	assert_eq!(Sixth.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Rehydrated = LibraryMaintain::Performance::Metrics::Emit_Verification(
		Root, None, None, None,
	)
	.expect("emit metrics after post-prune re-record");

	let Verification =
		Rehydrated.Verification.as_ref().expect("verification row");

	assert_eq!(Verification.Scenario_Runs, 6);

	assert_eq!(Verification.Outcomes_Scenario, 1);

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == "scenario:cache-probe"
	}));

	Incremental::Reset_Prune_State();
}

#[test]
fn Test_Cache_Prune_Heals_Corrupt_Removes_Stale_Suites_And_Invalidates_Cross_Owner()

 {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("test-cache-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let A = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	let C = TypeScript_Suite(
		"ts:Element/Common/Source/C.ts",

		"Element/Common/Source/C.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/C.ts",

		"export const c = 1;\n",
	);

	assert!(Impact::Record(Root, &A, false));

	assert!(Impact::Record(Root, &C, false));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-test",

		"Corrupt_Slot",

		"producer-corrupt",

		"source-corrupt",
	)
	.expect("corrupt key");

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	std::fs::remove_file(Root.join("Element/Common/Source/C.ts"))
		.expect("remove suite C file");

	let Report = LibraryMaintain::Test::Cache::Prune(
		Root,

		"Maintain.Test",

		None,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Corrupt, 1);

	assert!(Report.Pruned >= 1);

	assert!(Report.Kept >= 1);

	assert_eq!(
		Report
			.Namespaces
			.iter()
			.filter(|Each| Each.Namespace == "maintain-test")
			.count(),

		1
	);

	let Json = Report.To_JSON();

	assert_eq!(Json["schema"], "Land.VerificationCachePrune/1");

	assert_eq!(Json["corrupt"], 1);

	assert!(Impact::Cached(Root, &A, false));

	assert!(!Impact::Cached(Root, &C, false));

	assert!(
		LibraryMaintain::Test::Cache::Invalidate_Cross_Owner(
			Root,

			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs"
			)],
		) >= 1
	);

	assert!(!Impact::Cached(Root, &A, false));

	assert_eq!(
		LibraryMaintain::Test::Cache::Invalidate_Cross_Owner(
			Root,

			&[String::from("Element/Common/Source/Other.ts")],
		),

		0
	);

	assert!(Impact::Record(Root, &A, false));

	let After = LibraryMaintain::Test::Cache::Prune(
		Root,

		"Maintain.Test",

		None,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(After.Invalidated >= 1);

	assert!(
		After
			.Namespaces
			.iter()
			.any(|Each| Each.Namespace == "maintain-test" && Each.Kept >= 1)
	);

	Incremental::Reset_Prune_State();
}

#[test]
fn Watch_Invalidate_Changed_Evicts_Cross_Owner_And_Prunes_Verification_Cache() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("watch-cache-invalidate");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	assert_eq!(
		LibraryMaintain::Build::Watch::Invalidate_Changed(
			Root,

			&[String::from("Element/Common/Source/A.ts")],
		),

		0
	);

	assert!(Impact::Cached(Root, &Suite, false));

	assert!(
		LibraryMaintain::Build::Watch::Invalidate_Changed(
			Root,

			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs",
			)],
		) >= 1
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	let Report = LibraryMaintain::Build::Watch::Prune_Verification_Cache(Root);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Kept >= 1);

	assert!(Impact::Cached(Root, &Suite, false));

	std::fs::remove_file(Root.join("Element/Common/Source/A.ts"))
		.expect("remove suite file");

	let Pruned = LibraryMaintain::Build::Watch::Prune_Verification_Cache(Root);

	assert!(Pruned.Pruned >= 1);

	assert!(!Impact::Cached(Root, &Suite, false));

	Incremental::Reset_Prune_State();
}

#[test]
fn Pipeline_Prune_Verification_And_Deferred_Stages_Hooks() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("pipeline-cache");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let A = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	let C = TypeScript_Suite(
		"ts:Element/Common/Source/C.ts",

		"Element/Common/Source/C.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/C.ts",

		"export const c = 1;\n",
	);

	assert!(Impact::Record(Root, &A, false));

	assert!(Impact::Record(Root, &C, false));

	let Regenerate_Namespace =
		Incremental::Namespace_For_Stage("Maintain.Regenerate");

	let Stale_Regenerate = "retired-stage-key";

	let Stale_Identity = Incremental::Identity_From_Digests(
		&Regenerate_Namespace,

		"Maintain.Regenerate",

		Stale_Regenerate,

		"input",

		"owner",

		"gen",

		"config",
	)
	.expect("stale regenerate identity");

	assert!(Incremental::Record(
		Root,

		&Stale_Identity,

		"Maintain.Regenerate",

		Stale_Regenerate,
	));

	let Active_Key = LibraryMaintain::Build::Pipeline::Stage::All()[0]
		.Checkpoint_Key()
		.to_string();

	let Active_Identity = Incremental::Identity_From_Digests(
		&Regenerate_Namespace,

		"Maintain.Regenerate",

		&Active_Key,

		"input",

		"owner",

		"gen",

		"config",
	)
	.expect("active regenerate identity");

	assert!(Incremental::Record(
		Root,

		&Active_Identity,

		"Maintain.Regenerate",

		&Active_Key,
	));

	let Validate_Stage = "Maintain.Validate";

	let Validate_Namespace = Incremental::Namespace_For_Stage(Validate_Stage);

	let Validate_Identity = Incremental::Identity_From_Digests(
		&Validate_Namespace,

		Validate_Stage,

		"Validator_A",

		"input",

		"owner",

		"gen",

		"config",
	)
	.expect("validate identity");

	assert!(Incremental::Record(
		Root,

		&Validate_Identity,

		Validate_Stage,

		"Validator_A",
	));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-test",

		"Corrupt_Slot",

		"producer-corrupt",

		"source-corrupt",
	)
	.expect("corrupt key");

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Gate_Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-gate",

		"Corrupt_Gate_Slot",

		"producer-corrupt",

		"source-corrupt",
	)
	.expect("gate corrupt key");

	assert!(
		Manager
			.Write(&Gate_Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	std::fs::remove_file(Root.join("Element/Common/Source/C.ts"))
		.expect("remove suite C file");

	let Report = LibraryMaintain::Build::Pipeline::Prune_Verification(Root);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Corrupt, 1);

	assert!(Report.Pruned >= 1);

	assert!(Report.Kept >= 1);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Stage == "Maintain.Test"
	}));

	assert!(Report.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-gate"
			&& Each.Namespace != "maintain-typescript-validity"
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-regenerate"
			&& Each.Pruned >= 1
			&& Each.Kept >= 1
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-gate" && Each.Name == "Corrupt_Gate_Slot"
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-regenerate" && Each.Name == Stale_Regenerate
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-regenerate" && Each.Name == Active_Key
	}));

	assert!(Report.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-validate"
			&& Each.Namespace != "maintain-validate-certificate"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert_eq!(Incremental::Last_Prune().expect("last prune snapshot"), Report);

	assert!(
		Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);

	let Again = LibraryMaintain::Build::Pipeline::Prune_Verification(Root);

	assert_eq!(Again.Corrupt, 0);

	assert_eq!(Again.Pruned, 0);

	assert!(Again.Kept >= 1);

	assert_eq!(
		LibraryMaintain::Build::Pipeline::Invalidate_Verification(
			Root,

			&[String::from("Element/Common/Source/Other.ts")],
		),

		0
	);

	assert!(Impact::Cached(Root, &A, false));

	Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Pipeline::Run_Stages_Deferred(Root, &[])
		.expect("deferred stages");

	assert!(Incremental::Last_Prune().is_none());

	assert!(
		!Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);

	assert!(
		LibraryMaintain::Build::Pipeline::Invalidate_Verification(
			Root,

			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs"
			)],
		) >= 1
	);

	assert!(!Impact::Cached(Root, &A, false));

	assert!(Impact::Record(Root, &A, false));

	LibraryMaintain::Build::Pipeline::Run_Stages(Root, &[])
		.expect("direct stages");

	let Pruned = Incremental::Last_Prune().expect("direct prune snapshot");

	assert!(Pruned.Invalidated >= 1);

	assert!(Pruned.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Stage == "Maintain.Test"
	}));

	LibraryMaintain::Build::Pipeline::Run_Stages_Full(Root, &[])
		.expect("full stages");

	assert_eq!(
		Incremental::Last_Prune().expect("full run keeps snapshot"),

		Pruned
	);

	Incremental::Reset_Prune_State();
}

#[test]
fn Watch_Bypass_Plans_Skip_Verification_Maintenance_And_Cached_Plans_Run_Once()

{

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("watch-bypass");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Gate_Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-gate",

		"Corrupt_Gate_Slot",

		"producer-corrupt",

		"source-corrupt",
	)
	.expect("gate corrupt key");

	assert!(
		Manager
			.Write(&Gate_Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Shard_Stage = "Maintain.Provenance.Shard";

	let Shard_Namespace = Incremental::Namespace_For_Stage(Shard_Stage);

	let Stale_Shard_Identity = Incremental::Identity_From_Digests(
		&Shard_Namespace,

		Shard_Stage,

		"retired-shard",

		"input",

		"owner",

		"gen",

		"config",
	)
	.expect("stale shard identity");

	assert!(Incremental::Record(
		Root,

		&Stale_Shard_Identity,

		Shard_Stage,

		"retired-shard",
	));

	let Validate_Stage = "Maintain.Validate";

	let Validate_Namespace = Incremental::Namespace_For_Stage(Validate_Stage);

	let Validate_Identity = Incremental::Identity_From_Digests(
		&Validate_Namespace,

		Validate_Stage,

		"Validator_A",

		"input",

		"owner",

		"gen",

		"config",
	)
	.expect("validate identity");

	assert!(Incremental::Record(
		Root,

		&Validate_Identity,

		Validate_Stage,

		"Validator_A",
	));

	let Repo_Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

	let mut Selected = LibraryMaintain::Build::Watch::Map(
		&Repo_Root,

		&LibraryMaintain::Build::Watch::Batch::From_Paths(
			&Repo_Root,

			&[String::from("Element/Maintain/Configuration/Source/Gate.rs")],
		),
	)
	.expect("selected watch plan");

	Selected.Changed =
		vec![String::from("Element/Maintain/Configuration/Source/Registry.rs")];

	assert!(!Selected.Bypasses_Cache());

	let mut Full = Selected.clone();

	Full.Full_Fallback = false;

	Full.Verification.Mode = LibraryMaintain::Validate::Select::Mode::Full;

	assert!(Full.Bypasses_Cache());

	assert_eq!(
		LibraryMaintain::Build::Watch::Invalidate_Plan(Root, &Full, false),

		0
	);

	assert!(Impact::Cached(Root, &Suite, false));

	assert_eq!(Incremental::Last_Prune(), None);

	assert!(
		LibraryMaintain::Build::Watch::Prune_Plan(Root, &Full, false).is_none()
	);

	assert_eq!(Incremental::Last_Prune(), None);

	assert_eq!(
		LibraryMaintain::Build::Watch::Invalidate_Plan(Root, &Selected, true),

		0
	);

	assert!(Impact::Cached(Root, &Suite, false));

	assert!(
		LibraryMaintain::Build::Watch::Prune_Plan(Root, &Selected, true)
			.is_none()
	);

	assert!(
		LibraryMaintain::Build::Watch::Invalidate_Plan(Root, &Selected, false)
			>= 1
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	let Pruned =
		LibraryMaintain::Build::Watch::Prune_Plan(Root, &Selected, false)
			.expect("cached prune report");

	assert_eq!(Pruned.Failed, 0);

	assert!(Pruned.Invalidated >= 1);

	assert!(
		Pruned.Namespaces.iter().any(|Each| Each.Namespace == "maintain-test")
	);

	assert!(Pruned.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-gate"
			&& Each.Namespace != "maintain-typescript-validity"
	}));

	assert!(Pruned.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard" && Each.Pruned >= 1
	}));

	assert!(Pruned.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-validate"
			&& Each.Namespace != "maintain-validate-certificate"
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Name == "retired-shard"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-gate" && Each.Name == "Corrupt_Gate_Slot"
	}));

	assert_eq!(Incremental::Last_Prune().expect("last prune snapshot"), Pruned);

	let Test_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Selected,

		Changed: vec![String::from(
			"Element/Maintain/Configuration/Source/Registry.rs",
		)],

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	{
		let _Deferred =
			LibraryMaintain::Test::Cache::Defer_Maintenance_Scope::Enter();

		assert!(LibraryMaintain::Test::Cache::Maintenance_Deferred());

		let Inside =
			LibraryMaintain::Test::Cache::Maintain(Root, &Test_Plan, false);

		assert_eq!(Inside, Incremental::Prune_Report::default());
	}

	assert!(!LibraryMaintain::Test::Cache::Maintenance_Deferred());

	let Outside =
		LibraryMaintain::Test::Cache::Maintain(Root, &Test_Plan, false);

	assert_eq!(Outside.Failed, 0);

	Incremental::Reset_Prune_State();
}

#[test]
fn Provenance_Prune_Outcomes_Single_Pass_And_Clear_Last_Prune_Preserves_Pending()

 {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("provenance-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Active_Shard = LibraryMaintain::Provenance::Shard::Active_Names()
		.into_iter()
		.next()
		.expect("active shard name");

	let Record = |Stage: &str, Namespace: &str, Name: &str| -> bool {
		let Identity = Incremental::Identity_From_Digests(
			Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("provenance identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let Shard_Stage = "Maintain.Provenance.Shard";

	let Shard_Namespace = Incremental::Namespace_For_Stage(Shard_Stage);

	assert!(Record(Shard_Stage, &Shard_Namespace, &Active_Shard));

	assert!(Record(Shard_Stage, &Shard_Namespace, "retired-shard"));

	let Check_Stage = "Maintain.Provenance.Check";

	let Check_Namespace = Incremental::Namespace_For_Stage(Check_Stage);

	assert!(Record(Check_Stage, &Check_Namespace, "check"));

	assert!(Record(Check_Stage, &Check_Namespace, "retired-check"));

	let Certificate_Stage = "Maintain.Provenance.Certificate";

	let Certificate_Namespace =
		Incremental::Namespace_For_Stage(Certificate_Stage);

	let Certificates: Vec<String> = LibraryMaintain::Registry::Ledger::Fn()
		.Generators
		.iter()
		.filter(|Each| !Each.Certificate.is_empty())
		.map(|Each| Each.ID.clone())
		.collect();

	if let Some(Active_Certificate) = Certificates.first() {
		assert!(Record(
			Certificate_Stage,

			&Certificate_Namespace,

			Active_Certificate,
		));
	}

	assert!(Record(
		Certificate_Stage,

		&Certificate_Namespace,

		"retired-certificate",
	));

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-provenance-check",

		"Corrupt_Slot",

		"producer-corrupt",

		"source-corrupt",
	)
	.expect("corrupt key");

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Report = LibraryMaintain::Provenance::Run::Prune_Outcomes(Root);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Corrupt, 1);

	assert!(
		Report.Pruned
			>= match Certificates.is_empty() {
				true => 2,

				false => 3,
			}
	);

	assert!(Report.Namespaces.iter().all(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			|| Each.Namespace == "maintain-provenance-check"
			|| Each.Namespace == "maintain-provenance-certificate"
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Kept >= 1
			&& Each.Pruned >= 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-provenance-check"
			&& Each.Kept >= 1
			&& Each.Corrupt == 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-provenance-certificate" && Each.Kept >= 1
	}));

	if Certificates.is_empty() {
		assert!(Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-provenance-certificate"
				&& Each.Name == "retired-certificate"
		}));
	} else {
		assert!(Report.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-provenance-certificate"
				&& Each.Pruned >= 1
				&& Each.Kept >= 1
		}));

		assert!(!Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-provenance-certificate"
				&& Each.Name == "retired-certificate"
		}));

		assert!(Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-provenance-certificate"
				&& Each.Name == Certificates[0]
		}));
	}

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		1
	);

	assert!(Impact::Cached(Root, &Suite, false));

	assert_eq!(
		Manager
			.Entries()
			.iter()
			.filter(|Each| Each.Namespace == "maintain-test")
			.count(),

		1
	);

	assert_eq!(Incremental::Last_Prune().expect("last prune snapshot"), Report);

	Incremental::Reset_Prune_State();

	assert!(Impact::Record(Root, &Suite, false));

	assert!(
		Incremental::Invalidate_Cross_Owner(
			Root,

			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs"
			)],
		) >= 1
	);

	Incremental::Clear_Last_Prune();

	assert!(Incremental::Last_Prune().is_none());

	assert!(Incremental::Last_Invalidated() >= 1);

	let Consumed = Incremental::Prune_Except(
		Root,

		Incremental::Gate_Owned_Namespaces,

		None,

		Incremental::Maximum_Entries,
	);

	assert!(Consumed.Invalidated >= 1);

	assert_eq!(
		Incremental::Last_Prune().expect("prune snapshot after clear"),

		Consumed
	);

	Incremental::Reset_Prune_State();
}

#[test]
fn Generic_Prune_Excludes_Gate_And_Validate_Owned_Namespaces() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("generic-prune-exclusion");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	assert!(Record("Maintain.Gate", "Gate_Check"));

	assert!(Record("Maintain.TypeScriptValidity", "TS_Project"));

	assert!(Record("Maintain.Validate", "Validator_A"));

	assert!(Record("Maintain.Validate.Certificate", "Certificate_A"));

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	for Owned in Incremental::Validate_Owned_Namespaces {
		assert!(Incremental::Generic_Prune_Excluded_Namespaces.contains(Owned));
	}

	let Report = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
		Root,

		Incremental::Generic_Prune_Excluded_Namespaces,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	assert!(
		Report.Namespaces.iter().any(|Each| Each.Namespace == "maintain-test")
	);

	assert!(Report.Namespaces.iter().all(|Each| {
		!Incremental::Generic_Prune_Excluded_Namespaces
			.contains(&Each.Namespace.as_str())
	}));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	for (Namespace, Name) in [
		("maintain-gate", "Gate_Check"),

		("maintain-typescript-validity", "TS_Project"),

		("maintain-validate", "Validator_A"),

		("maintain-validate-certificate", "Certificate_A"),
	] {
		assert!(
			Manager
				.Entries()
				.iter()
				.any(|Each| Each.Namespace == Namespace && Each.Name == Name)
		);
	}

	let Generic_Snapshot =
		Incremental::Last_Prune().expect("generic prune snapshot");

	LibraryMaintain::Gate::Incremental::Prune_Owned(Root);

	let Gate_Report = Incremental::Last_Prune().expect("gate prune snapshot");

	assert_ne!(Gate_Report, Generic_Snapshot);

	assert!(Gate_Report.Namespaces.iter().all(|Each| {
		Incremental::Gate_Owned_Namespaces.contains(&Each.Namespace.as_str())
	}));

	assert!(
		Gate_Report.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-gate" && Each.Pruned >= 1
		})
	);

	assert!(Gate_Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-typescript-validity" && Each.Kept >= 1
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-gate" && Each.Name == "Gate_Check"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-typescript-validity"
			&& Each.Name == "TS_Project"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate-certificate"
			&& Each.Name == "Certificate_A"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	let Before_Bypass = Incremental::Last_Prune();

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		LibraryMaintain::Gate::Incremental::Prune_Owned(Root);
	}

	assert_eq!(Incremental::Last_Prune(), Before_Bypass);

	Incremental::Reset_Prune_State();
}

#[test]
fn Gate_Cached_Selected_Names_Clears_Stale_Last_Prune_When_Prune_Owned_Skips() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("gate-clear-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Seeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Seeded);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		let Outcomes = LibraryMaintain::Gate::Incremental::Run_Selected_Names(
			Root,

			&[],

			&[],

			true,
		);

		assert!(Outcomes.is_empty());
	}

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		1
	);

	let Reseeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("reseeded prune"), Reseeded);

	let Uncached = LibraryMaintain::Gate::Incremental::Run_Selected_Names(
		Root,

		&[],

		&[],

		false,
	);

	assert!(Uncached.is_empty());

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		2
	);

	let Reseeded_Again = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(
		Incremental::Last_Prune()
			.expect("reseeded prune before direct owned prune"),

		Reseeded_Again
	);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		LibraryMaintain::Gate::Incremental::Prune_Owned(Root);
	}

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		3
	);

	let Reseeded_Empty = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(
		Incremental::Last_Prune()
			.expect("reseeded prune before empty-root owned prune"),

		Reseeded_Empty
	);

	LibraryMaintain::Gate::Incremental::Prune_Owned(std::path::Path::new(""));

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		4
	);

	let Throwaway = Incremental::Identity_From_Digests(
		&Incremental::Namespace_For_Stage("Maintain.Gate"),

		"Maintain.Gate",

		"Throwaway_Gate",

		"input",

		"owner",

		"gen",

		"config",
	)
	.expect("gate identity");

	assert!(Incremental::Record(
		Root,

		&Throwaway,

		"Maintain.Gate",

		"Throwaway_Gate",
	));

	let Keep_Gate = Incremental::Identity_From_Digests(
		&Incremental::Namespace_For_Stage("Maintain.Gate"),

		"Maintain.Gate",

		"Keep_Gate",

		"input",

		"owner",

		"gen",

		"config",
	)
	.expect("keep gate identity");

	assert!(Incremental::Record(
		Root,

		&Keep_Gate,

		"Maintain.Gate",

		"Keep_Gate",
	));

	assert!(
		Incremental::Invalidate(Root, "Maintain.Gate", "Throwaway_Gate") >= 1
	);

	assert!(Incremental::Last_Invalidated() >= 1);

	let Cached_Empty = LibraryMaintain::Gate::Incremental::Run_Selected_Names(
		Root,

		&[],

		&[],

		true,
	);

	assert!(Cached_Empty.is_empty());

	let Repopulated =
		Incremental::Last_Prune().expect("cached gate prune snapshot");

	assert!(Repopulated.Namespaces.iter().all(|Each| {
		Incremental::Gate_Owned_Namespaces.contains(&Each.Namespace.as_str())
	}));

	assert!(
		Repopulated.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-gate" && Each.Kept >= 1
		})
	);

	assert!(Hosted::Stage::Cache::Manager_Of(Root).Entries().iter().any(
		|Each| {
			Each.Namespace == "maintain-gate" && Each.Name == "Keep_Gate"
		}
	));

	assert!(Repopulated.Invalidated >= 1);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		5
	);

	Incremental::Reset_Prune_State();
}

#[test]
fn Test_Cache_Maintain_Skips_Full_DryRun_And_Deferred_Plans() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("test-cache-maintain-skip");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Changed =
		vec![String::from("Element/Maintain/Configuration/Source/Registry.rs")];

	let Full_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Full,

		Changed: Changed.clone(),

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	assert_eq!(
		LibraryMaintain::Test::Cache::Maintain(Root, &Full_Plan, false),

		Incremental::Prune_Report::default()
	);

	assert!(Impact::Cached(Root, &Suite, false));

	let Unchanged_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Unchanged,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	assert_eq!(
		LibraryMaintain::Test::Cache::Maintain(Root, &Unchanged_Plan, false),

		Incremental::Prune_Report::default()
	);

	assert!(Impact::Cached(Root, &Suite, false));

	let Selected_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Selected,

		Changed,

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	assert_eq!(
		LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, true),

		Incremental::Prune_Report::default()
	);

	assert!(Impact::Cached(Root, &Suite, false));

	{
		let _Deferred =
			LibraryMaintain::Test::Cache::Defer_Maintenance_Scope::Enter();

		assert_eq!(
			LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, false),

			Incremental::Prune_Report::default()
		);
	}

	assert!(Impact::Cached(Root, &Suite, false));

	let Maintained =
		LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, false);

	assert_eq!(Maintained.Failed, 0);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	let Seeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Seeded);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		assert_eq!(
			LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, false),

			Incremental::Prune_Report::default()
		);
	}

	assert!(Impact::Cached(Root, &Suite, false));

	assert!(Incremental::Last_Prune().is_none());

	Incremental::Reset_Prune_State();
}

#[test]
fn Unchanged_Test_Shard_Run_Does_Not_Maintain_Cache() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("unchanged-shard-run");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Unchanged = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Unchanged,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Summary =
		LibraryMaintain::Test::Shard::Run(Root, &Unchanged, false, false)
			.expect("unchanged shard run");

	assert_eq!(Summary.Selected, 0);

	assert_eq!(Summary.Passed, 0);

	assert!(Impact::Cached(Root, &Suite, false));

	assert!(Incremental::Last_Prune().is_none());

	Incremental::Reset_Prune_State();
}

#[test]
fn Prune_Maintenance_Except_Retires_Regenerate_Shard_Scenario_And_Certificate_Rows()

 {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("maintenance-all-predicates");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let Active_Regenerate = LibraryMaintain::Build::Pipeline::Stage::All()[0]
		.Checkpoint_Key()
		.to_string();

	assert!(Record("Maintain.Regenerate", &Active_Regenerate));

	assert!(Record("Maintain.Regenerate", "retired-stage-key"));

	let Active_Shard = LibraryMaintain::Provenance::Shard::Active_Names()
		.into_iter()
		.next()
		.expect("active shard name");

	assert!(Record("Maintain.Provenance.Shard", &Active_Shard));

	assert!(Record("Maintain.Provenance.Shard", "retired-shard"));

	let Active_Certificates =
		LibraryMaintain::Validate::Certificate::Active_Paths();

	if let Some(Active_Certificate) = Active_Certificates.first() {
		assert!(Record("Maintain.Validate.Certificate", Active_Certificate));
	}

	assert!(Record("Maintain.Validate.Certificate", "retired-certificate"));

	assert!(Record("Maintain.Test", "scenario:retired-manifest-id"));

	assert!(Record("Maintain.Test", "scenario:runner-selftest"));

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Record("Maintain.Validate", "Validator_A"));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Gate_Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-gate",

		"Corrupt_Gate_Slot",

		"producer-corrupt",

		"source-corrupt",
	)
	.expect("gate corrupt key");

	assert!(
		Manager
			.Write(&Gate_Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Report = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
		Root,

		Incremental::Generic_Prune_Excluded_Namespaces,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-regenerate"
			&& Each.Pruned >= 1
			&& Each.Kept >= 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Pruned >= 1
			&& Each.Kept >= 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Pruned >= 1 && Each.Kept >= 2
	}));

	assert!(Report.Namespaces.iter().all(|Each| {
		!Incremental::Generic_Prune_Excluded_Namespaces
			.contains(&Each.Namespace.as_str())
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-regenerate"
			&& Each.Name == "retired-stage-key"
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Name == "retired-shard"
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:retired-manifest-id"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:runner-selftest"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-regenerate"
			&& Each.Name == Active_Regenerate
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Name == Active_Shard
	}));

	assert!(Impact::Cached(Root, &Suite, false));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-gate" && Each.Name == "Corrupt_Gate_Slot"
	}));

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		1
	);

	assert_eq!(Incremental::Last_Prune().expect("last prune snapshot"), Report);

	Incremental::Reset_Prune_State();
}

#[test]
fn Test_Impact_Plan_Print_Impact_Owner_Lines_Include_Closure_Owners() {

	let mut Impact = LibraryMaintain::Validate::Impact::Closure::Empty(
		LibraryMaintain::Validate::Select::Mode::Full,
	);

	Impact.Owners.push(String::from("Element/Maintain"));

	let Plan = Plan {
		Mode: Mode::Selected,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact,
	};

	assert_eq!(
		Plan.Impact_Owner_Lines(),

		vec![String::from("TEST-IMPACT  impact-owner Element/Maintain")]
	);

	let Json = Plan.To_JSON();

	assert_eq!(Json["impact"]["owners"][0], "Element/Maintain");
}

#[test]
fn Emit_Verification_Bypass_Wrappers_Clear_Sample_Prune_Without_Mutating_Snapshot()

 {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("metrics-bypass-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Pruned = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Pruned);

	let Bypass =
		LibraryMaintain::Performance::Metrics::Emit_Verification_With_Bypass(
			Root, None, None, None, true,
		)
		.expect("bypass emit");

	assert!(Bypass.Verification_Prune.is_none());

	assert!(Bypass.Package_Prune.is_none());

	assert_eq!(
		Incremental::Last_Prune().expect("process snapshot retained"),

		Pruned
	);

	let Release = LibraryMaintain::Performance::Metrics::Emit_Verification(
		Root,

		None,

		Some(
			LibraryMaintain::Performance::Metrics::Test_Selection::default()
				.With_Release(true),
		),

		None,
	)
	.expect("release emit");

	assert!(Release.Verification_Prune.is_none());

	assert!(Release.Package_Prune.is_none());

	assert_eq!(
		Incremental::Last_Prune().expect("process snapshot retained"),

		Pruned
	);

	let mut Full =
		LibraryMaintain::Performance::Metrics::Test_Selection::default();

	Full.Full = true;

	let Full_Report = LibraryMaintain::Performance::Metrics::Emit_Verification(
		Root,

		None,

		Some(Full),

		None,
	)
	.expect("full emit");

	assert!(Full_Report.Verification_Prune.is_none());

	assert!(Full_Report.Package_Prune.is_none());

	assert_eq!(
		Incremental::Last_Prune().expect("process snapshot retained"),

		Pruned
	);

	let Normal = LibraryMaintain::Performance::Metrics::Emit_Verification(
		Root, None, None, None,
	)
	.expect("normal emit");

	assert_eq!(Normal.Verification_Prune.as_ref(), Some(&Pruned));

	assert_eq!(Incremental::Last_Prune().expect("snapshot retained"), Pruned);

	Incremental::Reset_Prune_State();
}

#[test]
fn Emit_Process_Bypass_Clears_Sample_Prune_Without_Mutating_Snapshot() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("process-bypass-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Pruned = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Pruned);

	let Bypass =
		LibraryMaintain::Performance::Metrics::Emit_Process_With_Bypass(
			Root, None, None, true,
		)
		.expect("bypass process emit");

	assert!(Bypass.Verification_Prune.is_none());

	assert!(Bypass.Package_Prune.is_none());

	assert_eq!(
		Incremental::Last_Prune().expect("process snapshot retained"),

		Pruned
	);

	let Normal =
		LibraryMaintain::Performance::Metrics::Emit_Process(Root, None, None)
			.expect("normal process emit");

	assert_eq!(Normal.Verification_Prune.as_ref(), Some(&Pruned));

	assert_eq!(Incremental::Last_Prune().expect("snapshot retained"), Pruned);

	Incremental::Reset_Prune_State();
}

#[test]
fn Emit_Pipeline_Bypass_Clears_Caller_Supplied_Prune_In_Top_Level_And_Row() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("pipeline-bypass-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Pruned = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	let Bypass_Pipeline = LibraryMaintain::Build::Pipeline::Report {
		Selection: Some(
			LibraryMaintain::Build::Pipeline::Selection::Regenerate,
		),

		Stages: Vec::new(),

		Passed: true,

		Bypass: true,

		Verification_Prune: Some(Pruned.clone()),

		Impact: None,

		Shard_Provenance: None,

		Certificate_Outcomes: None,
	};

	let Bypass = LibraryMaintain::Performance::Metrics::Emit_Pipeline(
		Root,

		&Bypass_Pipeline,
	)
	.expect("emit bypass pipeline");

	assert!(Bypass.Verification_Prune.is_none());

	assert!(Bypass.Package_Prune.is_none());

	assert!(
		Bypass
			.Pipeline
			.as_ref()
			.expect("bypass pipeline row")
			.Verification_Prune
			.is_none()
	);

	let Normal_Pipeline = LibraryMaintain::Build::Pipeline::Report {
		Bypass: false,

		..Bypass_Pipeline
	};

	let Normal = LibraryMaintain::Performance::Metrics::Emit_Pipeline(
		Root,

		&Normal_Pipeline,
	)
	.expect("emit normal pipeline");

	assert_eq!(Normal.Verification_Prune.as_ref(), Some(&Pruned));

	assert_eq!(
		Normal
			.Pipeline
			.as_ref()
			.expect("normal pipeline row")
			.Verification_Prune
			.as_ref(),

		Some(&Pruned)
	);

	Incremental::Reset_Prune_State();
}

#[test]
fn Prune_Maintenance_Except_Certificate_Predicate_Prunes_Retired_And_Keeps_Active()

 {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("certificate-maintenance-predicate");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let Active_Certificates =
		LibraryMaintain::Validate::Certificate::Active_Paths();

	if let Some(Active_Certificate) = Active_Certificates.first() {
		assert!(Record("Maintain.Validate.Certificate", Active_Certificate));

		assert!(Record("Maintain.Validate.Certificate", "retired-certificate"));

		assert!(Record("Maintain.Validate", "Validator_A"));

		let Report = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
			Root,

			Incremental::Gate_Owned_Namespaces,

			LibraryMaintain::Test::Cache::Maximum_Entries,
		);

		assert_eq!(Report.Failed, 0);

		assert!(Report.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-validate-certificate"
				&& Each.Pruned >= 1
				&& Each.Kept >= 1
		}));

		assert!(Report.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-validate" && Each.Kept >= 1
		}));

		let Manager = Hosted::Stage::Cache::Manager_Of(Root);

		assert!(!Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-validate-certificate"
				&& Each.Name == "retired-certificate"
		}));

		assert!(Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-validate-certificate"
				&& Each.Name == Active_Certificate.as_str()
		}));

		assert!(Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
		}));

		assert!(Record(
			"Maintain.Validate.Certificate",

			"retired-certificate-2"
		));

		let Generic = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
			Root,

			Incremental::Generic_Prune_Excluded_Namespaces,

			LibraryMaintain::Test::Cache::Maximum_Entries,
		);

		assert!(Generic.Namespaces.iter().all(|Each| {
			Each.Namespace != "maintain-validate-certificate"
				&& Each.Namespace != "maintain-validate"
		}));

		assert!(Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-validate-certificate"
				&& Each.Name == "retired-certificate-2"
		}));
	}

	Incremental::Reset_Prune_State();
}

#[test]
fn Prune_Maintenance_Prunes_Removed_Suites_And_Scenarios_And_Keeps_Active() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("maintenance-test-pass");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let A = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	let C = TypeScript_Suite(
		"ts:Element/Common/Source/C.ts",

		"Element/Common/Source/C.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/C.ts",

		"export const c = 1;\n",
	);

	assert!(Impact::Record(Root, &A, false));

	assert!(Impact::Record(Root, &C, false));

	let Active_Scenario = format!(
		"scenario:{}",

		::Scenario::Builtin::Identifiers()
			.into_iter()
			.next()
			.expect("builtin scenario identifier")
	);

	assert!(Record("Maintain.Test", &Active_Scenario));

	assert!(Record("Maintain.Test", "scenario:retired-manifest-id"));

	assert!(Record("Maintain.Validate", "Validator_A"));

	std::fs::remove_file(Root.join("Element/Common/Source/C.ts"))
		.expect("remove suite C file");

	let Report = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	assert!(
		Report.Namespaces.iter().all(|Each| Each.Namespace == "maintain-test")
	);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Pruned >= 2 && Each.Kept >= 2
	}));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == C.Name
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:retired-manifest-id"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == A.Name
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Active_Scenario
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		1
	);

	assert_eq!(Incremental::Last_Prune().expect("last prune snapshot"), Report);

	Incremental::Reset_Prune_State();
}

#[test]
fn Test_Cache_Prune_Preserves_AdHoc_Scenario_Rows() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("prune-adhoc-scenario");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let C = TypeScript_Suite(
		"ts:Element/Common/Source/C.ts",

		"Element/Common/Source/C.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/C.ts",

		"export const c = 1;\n",
	);

	assert!(Impact::Record(Root, &C, false));

	assert!(Record("Maintain.Test", "scenario:custom-file-id"));

	std::fs::remove_file(Root.join("Element/Common/Source/C.ts"))
		.expect("remove suite C file");

	let Report = LibraryMaintain::Test::Cache::Prune(
		Root,

		"Maintain.Test",

		None,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == C.Name
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:custom-file-id"
	}));

	Incremental::Reset_Prune_State();
}

#[test]
fn Test_Cache_Prune_Except_Applies_Suite_Predicate_And_Excluded_Namespace() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("prune-except-suite");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let C = TypeScript_Suite(
		"ts:Element/Common/Source/C.ts",

		"Element/Common/Source/C.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/C.ts",

		"export const c = 1;\n",
	);

	assert!(Impact::Record(Root, &C, false));

	assert!(Record("Maintain.Test", "scenario:custom-file-id"));

	assert!(Record("Maintain.Validate", "Validator_A"));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Gate_Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-gate",

		"Corrupt_Gate_Slot",

		"producer-corrupt",

		"source-corrupt",
	)
	.expect("gate corrupt key");

	assert!(
		Manager
			.Write(&Gate_Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	std::fs::remove_file(Root.join("Element/Common/Source/C.ts"))
		.expect("remove suite C file");

	let Report = LibraryMaintain::Test::Cache::Prune_Except(
		Root,

		Incremental::Gate_Owned_Namespaces,

		None,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Pruned >= 1 && Each.Kept >= 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Kept >= 1
	}));

	assert!(Report.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-gate"
			&& Each.Namespace != "maintain-typescript-validity"
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == C.Name
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:custom-file-id"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-gate" && Each.Name == "Corrupt_Gate_Slot"
	}));

	Incremental::Reset_Prune_State();
}

#[test]
fn Provenance_Prune_Outcomes_Is_NoOp_Under_Bypass_Scope() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("provenance-prune-bypass");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Shard_Stage = "Maintain.Provenance.Shard";

	let Shard_Namespace = Incremental::Namespace_For_Stage(Shard_Stage);

	let Identity = Incremental::Identity_From_Digests(
		&Shard_Namespace,

		Shard_Stage,

		"retired-shard",

		"input",

		"owner",

		"gen",

		"config",
	)
	.expect("shard identity");

	assert!(Incremental::Record(Root, &Identity, Shard_Stage, "retired-shard"));

	let Throwaway_Identity = Incremental::Identity_From_Digests(
		&Shard_Namespace,

		Shard_Stage,

		"throwaway-shard",

		"input",

		"owner",

		"gen",

		"config",
	)
	.expect("throwaway shard identity");

	assert!(Incremental::Record(
		Root,

		&Throwaway_Identity,

		Shard_Stage,

		"throwaway-shard",
	));

	assert!(Incremental::Invalidate(Root, Shard_Stage, "throwaway-shard") >= 1);

	assert!(Incremental::Last_Invalidated() >= 1);

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Seeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Seeded);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		LibraryMaintain::Provenance::Run::Prune_Outcomes(Root);
	}

	assert!(Incremental::Last_Prune().is_none());

	assert!(Incremental::Last_Invalidated() >= 1);

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		1
	);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Name == "retired-shard"
	}));

	LibraryMaintain::Provenance::Run::Prune_Outcomes(Root);

	let Pruned = Incremental::Last_Prune().expect("provenance prune snapshot");

	assert!(Pruned.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard" && Each.Pruned >= 1
	}));

	assert!(Pruned.Invalidated >= 1);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		2
	);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Name == "retired-shard"
	}));

	Incremental::Reset_Prune_State();
}

#[test]
fn Prune_And_Prune_Maintenance_Except_Are_NoOp_Under_Bypass_Scope() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("prune-bypass-scope");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let A = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	let C = TypeScript_Suite(
		"ts:Element/Common/Source/C.ts",

		"Element/Common/Source/C.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/C.ts",

		"export const c = 1;\n",
	);

	assert!(Impact::Record(Root, &A, false));

	let Seeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Seeded);

	assert!(Impact::Record(Root, &C, false));

	assert!(Record("Maintain.Test", "scenario:retired-manifest-id"));

	let B = TypeScript_Suite(
		"ts:Element/Common/Source/B.ts",

		"Element/Common/Source/B.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/B.ts",

		"export const b = 1;\n",
	);

	assert!(Impact::Record(Root, &B, false));

	assert!(Incremental::Invalidate(Root, "Maintain.Test", &B.Name) >= 1);

	assert!(Incremental::Last_Invalidated() >= 1);

	assert!(Impact::Cached(Root, &A, false));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-test",

		"Corrupt_Slot",

		"producer-corrupt",

		"source-corrupt",
	)
	.expect("corrupt key");

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	std::fs::remove_file(Root.join("Element/Common/Source/C.ts"))
		.expect("remove suite C file");

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		assert_eq!(
			LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
				Root,

				Incremental::Generic_Prune_Excluded_Namespaces,

				LibraryMaintain::Test::Cache::Maximum_Entries,
			),

			Incremental::Prune_Report::default()
		);

		assert_eq!(
			LibraryMaintain::Test::Cache::Prune(
				Root,

				"Maintain.Test",

				None,

				LibraryMaintain::Test::Cache::Maximum_Entries,
			),

			Incremental::Prune_Report::default()
		);

		assert_eq!(
			LibraryMaintain::Test::Cache::Prune_Maintenance(
				Root,

				LibraryMaintain::Test::Cache::Maximum_Entries,
			),

			Incremental::Prune_Report::default()
		);

		assert_eq!(
			Incremental::Prune_Except(
				Root,

				Incremental::Generic_Prune_Excluded_Namespaces,

				None,

				Incremental::Maximum_Entries,
			),

			Incremental::Prune_Report::default()
		);
	}

	assert!(Incremental::Last_Prune().is_none());

	assert!(Incremental::Last_Invalidated() >= 1);

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		1
	);

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == C.Name
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:retired-manifest-id"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == "Corrupt_Slot"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == A.Name
	}));

	let Report = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
		Root,

		Incremental::Generic_Prune_Excluded_Namespaces,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Invalidated >= 1);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		2
	);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Pruned >= 2
			&& Each.Corrupt >= 1
			&& Each.Kept >= 1
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == C.Name
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:retired-manifest-id"
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == "Corrupt_Slot"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == A.Name
	}));

	assert_eq!(Incremental::Last_Prune().expect("prune snapshot"), Report);

	Incremental::Reset_Prune_State();
}

#[test]
fn Invalidate_Hooks_Are_NoOp_Under_Bypass_Scope() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("invalidate-bypass-scope");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Record("Maintain.Validate", "Validator_A"));

	let Seeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Seeded);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		assert_eq!(Incremental::Invalidate_Stage(Root, "Maintain.Test"), 0);

		assert_eq!(
			Incremental::Invalidate(Root, "Maintain.Test", &Suite.Name),

			0
		);

		assert_eq!(
			Incremental::Invalidate_Generator(
				Root,

				"Maintain.Test",

				&Suite.Name,

				"other-generator",
			),

			0
		);

		assert_eq!(
			Incremental::Invalidate_Cross_Owner(
				Root,

				&[String::from(
					"Element/Maintain/Configuration/Source/Registry.rs",
				)],
			),

			0
		);
	}

	assert!(Incremental::Last_Prune().is_none());

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert!(
		Incremental::Invalidate_Generator(
			Root,

			"Maintain.Test",

			&Suite.Name,

			"other-generator",
		) >= 1
	);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	assert!(Incremental::Last_Invalidated() >= 1);

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Incremental::Invalidate(Root, "Maintain.Test", &Suite.Name) >= 1);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Incremental::Invalidate_Stage(Root, "Maintain.Test") >= 1);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(
		Incremental::Invalidate_Cross_Owner(
			Root,

			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs",
			)],
		) >= 1
	);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	Incremental::Reset_Prune_State();
}

#[test]
fn Test_Cache_Maintain_Clears_Last_Prune_On_NoOp_Paths() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("test-cache-maintain-clear");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Changed =
		vec![String::from("Element/Maintain/Configuration/Source/Registry.rs")];

	let Full_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Full,

		Changed: Changed.clone(),

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Unchanged_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Unchanged,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Selected_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Selected,

		Changed,

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Seed = |Label: &str| -> Incremental::Prune_Report {
		let Seeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
			Root,

			LibraryMaintain::Test::Cache::Maximum_Entries,
		);

		assert_eq!(Incremental::Last_Prune().expect(Label), Seeded);

		Seeded
	};

	Seed("full seed");

	assert_eq!(
		LibraryMaintain::Test::Cache::Maintain(Root, &Full_Plan, false),

		Incremental::Prune_Report::default()
	);

	assert!(Incremental::Last_Prune().is_none());

	Seed("dry seed");

	assert_eq!(
		LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, true),

		Incremental::Prune_Report::default()
	);

	assert!(Incremental::Last_Prune().is_none());

	Seed("unchanged seed");

	assert_eq!(
		LibraryMaintain::Test::Cache::Maintain(Root, &Unchanged_Plan, false),

		Incremental::Prune_Report::default()
	);

	assert!(Incremental::Last_Prune().is_none());

	let Deferred_Seeded = Seed("deferred seed");

	{
		let _Deferred =
			LibraryMaintain::Test::Cache::Defer_Maintenance_Scope::Enter();

		assert_eq!(
			LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, false),

			Incremental::Prune_Report::default()
		);
	}

	assert_eq!(
		Incremental::Last_Prune()
			.expect("deferred scope preserves caller snapshot"),

		Deferred_Seeded
	);

	Seed("bypass seed");

	let Throwaway = Incremental::Identity_From_Digests(
		&Incremental::Namespace_For_Stage("Maintain.Test"),

		"Maintain.Test",

		"ts:Element/Common/Source/Throwaway.ts",

		"input",

		"owner",

		"gen",

		"config",
	)
	.expect("throwaway identity");

	assert!(Incremental::Record(
		Root,

		&Throwaway,

		"Maintain.Test",

		"ts:Element/Common/Source/Throwaway.ts",
	));

	assert!(
		Incremental::Invalidate(
			Root,

			"Maintain.Test",

			"ts:Element/Common/Source/Throwaway.ts",
		) >= 1
	);

	assert!(Incremental::Last_Invalidated() >= 1);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		assert_eq!(
			LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, false),

			Incremental::Prune_Report::default()
		);
	}

	assert!(Incremental::Last_Prune().is_none());

	assert!(Incremental::Last_Invalidated() >= 1);

	assert!(Impact::Cached(Root, &Suite, false));

	let Maintained =
		LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, false);

	assert_eq!(Maintained.Failed, 0);

	assert!(Maintained.Invalidated >= 2);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(
		Incremental::Last_Prune().expect("selected prune snapshot"),

		Maintained
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	Incremental::Reset_Prune_State();
}

#[test]
fn Defer_Maintenance_Scope_Nests_And_Restores() {

	let _Serial = Serial::Fn();

	assert!(!LibraryMaintain::Test::Cache::Maintenance_Deferred());

	{
		let _Outer =
			LibraryMaintain::Test::Cache::Defer_Maintenance_Scope::Enter();

		assert!(LibraryMaintain::Test::Cache::Maintenance_Deferred());

		{
			let _Inner =
				LibraryMaintain::Test::Cache::Defer_Maintenance_Scope::Enter();

			assert!(LibraryMaintain::Test::Cache::Maintenance_Deferred());
		}

		assert!(LibraryMaintain::Test::Cache::Maintenance_Deferred());
	}

	assert!(!LibraryMaintain::Test::Cache::Maintenance_Deferred());
}

#[test]
fn Bypass_Scope_Inherit_Propagates_To_Worker_Threads() {

	let _Serial = Serial::Fn();

	assert!(!Incremental::Bypass_Active());

	let Outer = Incremental::Bypass_Scope::Enter();

	assert!(Incremental::Bypass_Active());

	let Seen = std::thread::spawn(|| {
		assert!(!Incremental::Bypass_Active());

		{
			let _Inherited = Incremental::Bypass_Scope::Inherit(true);

			assert!(Incremental::Bypass_Active());
		}

		assert!(!Incremental::Bypass_Active());
	})
	.join();

	assert!(Seen.is_ok());

	drop(Outer);

	assert!(!Incremental::Bypass_Active());

	let None_Guard = Incremental::Bypass_Scope::Inherit(false);

	assert!(None_Guard.is_none());

	assert!(!Incremental::Bypass_Active());

	let Outer_Again = Incremental::Bypass_Scope::Enter();

	assert!(Incremental::Bypass_Active());

	let Nested = Incremental::Bypass_Scope::Inherit(true);

	assert!(Incremental::Bypass_Active());

	drop(Nested);

	assert!(Incremental::Bypass_Active());

	let None_Active = Incremental::Bypass_Scope::Inherit(false);

	assert!(None_Active.is_none());

	assert!(Incremental::Bypass_Active());

	drop(Outer_Again);

	assert!(!Incremental::Bypass_Active());
}

#[test]
fn Impact_Run_With_Selected_Plan_Under_Bypass_Runs_Uncached_And_Does_Not_Record()

 {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("impact-bypass-run-with");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",

		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Plan = Plan {
		Mode: Mode::Selected,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Calls = AtomicUsize::new(0);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		let Summary = LibraryMaintain::Test::Impact::Run_With(
			Root,

			&Plan,

			false,

			false,

			|Each| {
				assert_eq!(Each.Name, Suite.Name);

				Calls.fetch_add(1, Ordering::Relaxed);

				Ok(())
			},
		)
		.expect("bypass run");

		assert_eq!(Summary.Selected, 1);

		assert_eq!(Summary.Passed, 1);

		assert_eq!(Summary.Cached, 0);
	}

	assert_eq!(Calls.load(Ordering::Relaxed), 1);

	assert!(Impact::Cached(Root, &Suite, false));

	let Cached_Summary = LibraryMaintain::Test::Impact::Run_With(
		Root,

		&Plan,

		false,

		false,

		|_| Err(String::from("cached pass must not execute the suite")),
	)
	.expect("cached run");

	assert_eq!(Cached_Summary.Selected, 1);

	assert_eq!(Cached_Summary.Cached, 1);

	assert_eq!(Cached_Summary.Failed, 0);

	assert_eq!(Calls.load(Ordering::Relaxed), 1);

	Incremental::Reset_Prune_State();
}

#[test]
fn Defer_Maintenance_Scope_Is_Thread_Local() {

	let _Serial = Serial::Fn();

	assert!(!LibraryMaintain::Test::Cache::Maintenance_Deferred());

	let Outer = LibraryMaintain::Test::Cache::Defer_Maintenance_Scope::Enter();

	assert!(LibraryMaintain::Test::Cache::Maintenance_Deferred());

	let Seen = std::thread::spawn(|| {
		LibraryMaintain::Test::Cache::Maintenance_Deferred()
	})
	.join();

	assert_eq!(Seen.ok(), Some(false));

	assert!(LibraryMaintain::Test::Cache::Maintenance_Deferred());

	drop(Outer);

	assert!(!LibraryMaintain::Test::Cache::Maintenance_Deferred());
}

#[test]
fn Prune_Maintenance_Keeps_Active_Builtin_Scenario_Two_Output_Row() {

	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("builtin-scenario-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Result =
		::Scenario::Runner::Run(Root, "runner-selftest", false, &Overrides)
			.expect("runner-selftest runs");

	assert_eq!(Result.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:runner-selftest"
	}));

	let Removed_First = Incremental::Identity_From_Digests(
		&Incremental::Namespace_For_Stage("Maintain.Test"),

		"Maintain.Test",

		"scenario:retired-manifest-id",

		"input",

		"owner",

		"gen",

		"config",
	)
	.expect("removed scenario identity");

	assert!(Incremental::Record(
		Root,

		&Removed_First,

		"Maintain.Test",

		"scenario:retired-manifest-id",
	));

	let Pruned = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Pruned.Failed, 0);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:retired-manifest-id"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:runner-selftest"
	}));

	let Outcomes = Incremental::Outcomes(Root);

	assert!(
		Outcomes.iter().any(|Each| { Each.Name == "scenario:runner-selftest" })
	);

	assert!(
		!Outcomes
			.iter()
			.any(|Each| { Each.Name == "scenario:retired-manifest-id" })
	);

	let Removed_Identity = Incremental::Identity_From_Digests(
		&Incremental::Namespace_For_Stage("Maintain.Test"),

		"Maintain.Test",

		"scenario:retired-manifest-id",

		"input",

		"owner",

		"gen",

		"config",
	)
	.expect("removed scenario identity");

	assert!(Incremental::Record(
		Root,

		&Removed_Identity,

		"Maintain.Test",

		"scenario:retired-manifest-id",
	));

	let Except_Report = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
		Root,

		Incremental::Generic_Prune_Excluded_Namespaces,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Except_Report.Failed, 0);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:retired-manifest-id"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:runner-selftest"
	}));

	let Outcomes_After = Incremental::Outcomes(Root);

	assert!(
		Outcomes_After
			.iter()
			.any(|Each| { Each.Name == "scenario:runner-selftest" })
	);

	assert!(
		!Outcomes_After
			.iter()
			.any(|Each| { Each.Name == "scenario:retired-manifest-id" })
	);

	let Generic_Report =
		Incremental::Prune(Root, "", None, Incremental::Maximum_Entries);

	assert_eq!(Generic_Report.Failed, 0);

	assert_eq!(Generic_Report.Corrupt, 0);

	assert!(
		Generic_Report.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-test" && Each.Kept >= 1
		})
	);

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:runner-selftest"
	}));

	let Final_Outcomes = Incremental::Outcomes(Root);

	assert!(
		Final_Outcomes
			.iter()
			.any(|Each| { Each.Name == "scenario:runner-selftest" })
	);

	Incremental::Reset_Prune_State();
}

use TestSupport::{Environment, Scratch, Serial, Stage::Capture};
