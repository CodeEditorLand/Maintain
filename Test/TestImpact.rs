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
//!   report (`Performance::Metrics::Read_Report`) with `Verification` test/shard
//!   counts, shared `Outcomes` ledger counts, test selection/execution and
//!   Full/Release flags; failed runs persist failure telemetry and an unchanged
//!   plan leaves the stored report untouched.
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

const MANIFEST:&str = "[package]\nname = \"Maintain\"\nversion = \"0.0.0\"\n\n[[test]]\nname = \"Validate\"\npath = \"Test/Validate.rs\"\n";

fn Temp(Label:&str) -> TestSupport::Scratch::Temp::Guard {
	static NEXT:AtomicUsize = AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-test-impact",
		&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	);

	std::fs::create_dir_all(Temp.Root.join("Target"))
		.expect("create temporary root");

	Temp
}
fn Write_Manifests(Temp:&TestSupport::Scratch::Temp::Guard) {
	Scratch::Write::Fn(&Temp.Root, "Element/Maintain/Cargo.toml", MANIFEST);

	Scratch::Write::Fn(&Temp.Root, 
		"Element/Maintain/CodegenContract/Cargo.toml",
		"[package]\nname = \"CodegenContract\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(&Temp.Root, 
		"Element/Maintain/Generator/Cargo.toml",
		"[package]\nname = \"Generator\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(&Temp.Root, 
		"Element/Maintain/Scenario/Cargo.toml",
		"[package]\nname = \"Scenario\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(&Temp.Root, 
		"Element/Common/Cargo.toml",
		"[package]\nname = \"Common\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(&Temp.Root, 
		"Element/Mountain/Cargo.toml",
		"[package]\nname = \"Mountain\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(&Temp.Root, 
		"Substrate/Hosted/Cargo.toml",
		"[package]\nname = \"Hosted\"\nversion = \"0.0.0\"\n",
	);
}

fn TypeScript_Suite(Name:&str, Path:&str) -> Suite {
	Suite {
		Kind:Kind::TypeScript,

		Name:Name.to_string(),

		Path:Path.to_string(),

		Package:String::from("Element/Common"),

		Package_Name:String::new(),

		Target:String::new(),

		Filters:Vec::new(),

		Negative_Controls:false,

		Reasons:Vec::new(),
	}
}

#[test]
fn Selects_Only_Affected_Rust_Vitest_TypeScript_And_Negative_Controls() {
	let _Serial = Serial::Fn();

	let Temp = Temp("select");

	Write_Manifests(&Temp);

	Scratch::Write::Fn(&Temp.Root, "Element/Maintain/Test/Validate.rs", "// fixture\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tests/SessionScope.test.ts", "// fixture\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(&Temp.Root, 
		"Element/Common/package.json",
		"{\"devDependencies\":{\"vitest\":\"5.1.2\"}}\n",
	);

	let Root = &Temp.Root;

	let Unchanged = Impact::Build(
		Root,
		&Request { Changed_Files:Some(Vec::new()), ..Request::default() },
	)
	.expect("unchanged plan");

	assert_eq!(Unchanged.Mode, Mode::Unchanged);

	assert!(Unchanged.Suites.is_empty());

	assert_eq!(Unchanged.To_JSON()["schema"], "Land.TestImpact/1");

	let Rust = Impact::Build(
		Root,
		&Request {
			Changed_Files:Some(vec![String::from(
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
			Changed_Files:Some(vec![String::from(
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
			Changed_Files:Some(vec![String::from(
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
			Changed_Files:Some(vec![String::from("Unmapped/Probe.bin")]),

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
			Changed_Files:Some(Vec::new()),

			Owners:vec![String::from("Common")],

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

	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Clock.ts", "export const clock = 1;\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Other.ts", "export const other = 1;\n");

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
	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Clock.ts", "export const clock = 2;\n");

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	// Owner tree change invalidates the cached pass.
	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Other.ts", "export const other = 2;\n");

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	// Test digest change (filters) invalidates the cached pass.
	let Filtered =
		Suite { Filters:vec![String::from("extra title")], ..Suite.clone() };

	assert!(!Impact::Cached(Root, &Filtered, false));

	// Configuration change (check mode) invalidates the cached pass.
	assert!(!Impact::Cached(Root, &Suite, true));
}

#[test]
fn Failed_Outcome_Is_Never_Cached_And_Negative_Controls_Always_Run() {
	let _Serial = Serial::Fn();

	let Temp = Temp("failed");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Clock.ts", "export const clock = 1;\n");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",
		"Element/Common/Source/Clock.ts",
	);

	let Selected = Plan {
		Mode:Mode::Selected,

		Changed:vec![Suite.Path.clone()],

		Unmapped:Vec::new(),

		Suites:vec![Suite.clone()],

		Notes:Vec::new(),
		Impact:Default::default(),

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

	assert_eq!(Passed, Summary { Selected:1, Passed:1, Cached:0, Failed:0 });

	assert_eq!(Calls.get(), 2);

	assert!(Impact::Cached(Root, &Suite, false));

	let Reused = Impact::Run_With(Root, &Selected, false, false, |_| {
		Calls.set(Calls.get() + 1);

		Ok(())
	})
	.expect("cached run");

	assert_eq!(Reused, Summary { Selected:1, Passed:0, Cached:1, Failed:0 });

	assert_eq!(Calls.get(), 2);

	// An input change invalidates the cached pass and reruns the suite.
	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Clock.ts", "export const clock = 3;\n");

	let Again = Impact::Run_With(Root, &Selected, false, false, |_| {
		Calls.set(Calls.get() + 1);

		Ok(())
	})
	.expect("invalidated run");

	assert_eq!(Again, Summary { Selected:1, Passed:1, Cached:0, Failed:0 });

	assert_eq!(Calls.get(), 3);

	// Negative controls always run, even when a pass marker exists.
	let Control = Suite {
		Name:String::from("ts-negative"),

		Negative_Controls:true,

		..Suite.clone()
	};

	assert!(Impact::Record(Root, &Control, false));

	assert!(Impact::Cached(Root, &Control, false));

	let Control_Plan = Plan {
		Mode:Mode::Selected,

		Changed:vec![Control.Path.clone()],

		Unmapped:Vec::new(),

		Suites:vec![Control.clone()],

		Notes:Vec::new(),
		Impact:Default::default(),

	};

	let Control_Run =
		Impact::Run_With(Root, &Control_Plan, false, false, |_| {
			Calls.set(Calls.get() + 1);

			Ok(())
		})
		.expect("negative control run");

	assert_eq!(
		Control_Run,
		Summary { Selected:1, Passed:1, Cached:0, Failed:0 }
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
		Mode:Mode::Selected,

		Changed:Vec::new(),

		Unmapped:Vec::new(),

		Suites:vec![Missing],

		Notes:Vec::new(),
		Impact:Default::default(),

	};

	let Missing_Run =
		Impact::Run_With(Root, &Missing_Plan, false, false, |_| {
			Calls.set(Calls.get() + 1);

			Ok(())
		})
		.expect("uncacheable run");

	assert_eq!(
		Missing_Run,
		Summary { Selected:1, Passed:1, Cached:0, Failed:0 }
	);

	assert_eq!(Calls.get(), 5);
}

#[test]
fn Full_And_Release_Run_Complete_Suites_Without_Caching() {
	let _Serial = Serial::Fn();

	let Temp = Temp("full");

	Scratch::Write::Fn(&Temp.Root, 
		"Element/Common/package.json",
		"{\"devDependencies\":{\"vitest\":\"5.1.2\"}}\n",
	);

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	for Plan_Request in [
		Request::default(),
		Request { Release:true, ..Request::default() },
		Request { Full:true, ..Request::default() },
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

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tests/SessionScope.test.ts", "// fixture\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	let Root = &Temp.Root;

	let Plan = Impact::Build(
		Root,
		&Request {
			Changed_Files:Some(vec![String::from(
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

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{\"compilerOptions\":{}}\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Clock.ts", "export const clock = 1;\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Other.ts", "export const other = 1;\n");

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
	Scratch::Write::Fn(&Temp.Root, 
		"Element/Common/tsconfig.json",
		"{\"compilerOptions\":{\"strict\":true}}\n",
	);

	assert!(!Impact::Cached(Root, &File, false));

	assert!(Impact::Record(Root, &File, false));

	assert!(Impact::Cached(Root, &File, false));

	// Script file change invalidates the cached typecheck.
	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Clock.ts", "export const clock = 2;\n");

	assert!(!Impact::Cached(Root, &File, false));

	assert!(Impact::Record(Root, &File, false));

	assert!(Impact::Cached(Root, &File, false));

	// Another file in the owner tree invalidates through the owner digest.
	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Other.ts", "export const other = 2;\n");

	assert!(!Impact::Cached(Root, &File, false));

	assert!(Impact::Record(Root, &File, false));

	assert!(Impact::Cached(Root, &File, false));

	// Project suite: changing tsconfig invalidates it too.
	let Project =
		TypeScript_Suite("ts-project:Element/Common", "Element/Common");

	assert!(!Impact::Cached(Root, &Project, false));

	assert!(Impact::Record(Root, &Project, false));

	assert!(Impact::Cached(Root, &Project, false));

	Scratch::Write::Fn(&Temp.Root, 
		"Element/Common/tsconfig.json",
		"{\"compilerOptions\":{\"strict\":false}}\n",
	);

	assert!(!Impact::Cached(Root, &Project, false));

	// A script under a package without tsconfig is cacheable and adding a
	// tsconfig invalidates it.
	Scratch::Write::Fn(&Temp.Root, "Element/Other/Source/Thing.ts", "export const thing = 1;\n");

	let Bare = Suite {
		Package:String::from("Element/Other"),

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
			Kind:Kind::Rust,

			Name:String::from("rust:Maintain:Validate"),

			Path:String::from("Element/Maintain/Test/Validate.rs"),

			Package:String::from("Element/Maintain"),

			Package_Name:String::from("Maintain"),

			Target:String::from("Validate"),

			Filters:Vec::new(),

			Negative_Controls:false,

			Reasons:Vec::new(),
		},
		Suite {
			Kind:Kind::Rust,

			Name:String::from("rust:Maintain:Gate"),

			Path:String::from("Element/Maintain/Test/Gate.rs"),

			Package:String::from("Element/Maintain"),

			Package_Name:String::from("Maintain"),

			Target:String::from("Gate"),

			Filters:Vec::new(),

			Negative_Controls:false,

			Reasons:Vec::new(),
		},
		Suite {
			Kind:Kind::Vitest,

			Name:String::from(
				"vitest:Element/Common/tests/SessionScope.test.ts",
			),

			Path:String::from("Element/Common/tests/SessionScope.test.ts"),

			Package:String::from("Element/Common"),

			Package_Name:String::new(),

			Target:String::new(),

			Filters:Vec::new(),

			Negative_Controls:false,

			Reasons:Vec::new(),
		},
	];

	let Plan = Plan {
		Mode:Mode::Selected,

		Changed:Vec::new(),

		Unmapped:Vec::new(),

		Suites,

		Notes:Vec::new(),
		Impact:Default::default(),

	};

	let First = LibraryMaintain::Test::Shard::Groups(&Plan);

	let Second = LibraryMaintain::Test::Shard::Groups(&Plan);

	assert_eq!(First, Second);

	let Names:Vec<String> = First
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
		Parallelism:16,

		Available_Memory_Bytes:Some(2 * 1024 * 1024 * 1024),
	};

	assert_eq!(LibraryMaintain::Test::Shard::Resolve(Two_Gib, None), 1);

	let Eight_Gib = Hosted::Execution::Worker::Resources {
		Parallelism:16,

		Available_Memory_Bytes:Some(8 * 1024 * 1024 * 1024),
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

	Scratch::Write::Fn(&Temp.Root, "Element/Maintain/Test/Validate.rs", "// fixture one\n");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = Suite {
		Kind:Kind::Rust,

		Name:String::from("rust:Maintain:Validate"),

		Path:String::from("Element/Maintain/Test/Validate.rs"),

		Package:String::from("Element/Maintain"),

		Package_Name:String::from("Maintain"),

		Target:String::from("Validate"),

		Filters:Vec::new(),

		Negative_Controls:false,

		Reasons:Vec::new(),
	};

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	Scratch::Write::Fn(&Temp.Root, "Element/Maintain/Test/Validate.rs", "// fixture two\n");

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	Scratch::Write::Fn(&Temp.Root, "Element/Maintain/Test/Other.rs", "// owner tree change\n");

	assert!(!Impact::Cached(Root, &Suite, false));
}

#[test]
fn Shared_Outcome_Cache_Ledger_Spans_Validate_Gate_Test_And_Invalidates() {
	let _Serial = Serial::Fn();

	let Temp = Temp("shared-ledger");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Clock.ts", "export const clock = 1;\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Other.ts", "export const other = 1;\n");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Input_Path = "Element/Common/Source/Clock.ts";

	let Build_Identity =
		|Stage:&str, Name:&str| -> Hosted::Stage::Cache::Identity {
			let Row =
				Incremental::Content_Digest(Root, "shared input", Input_Path)
					.expect("input row");

			let Owner_Row = Incremental::Content_Digest(
				Root,
				"shared owner",
				"Element/Common",
			)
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

	assert!(matches!(
		Gate_First.Cache,
		Hosted::Stage::Cache_Status::Miss
	));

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

	assert!(matches!(
		Gate_Second.Cache,
		Hosted::Stage::Cache_Status::Hit
	));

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

	assert!(matches!(
		Test_Second.Cache,
		Hosted::Stage::Cache_Status::Hit
	));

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
		At:String::from("derivation:Other#Output"),

		Digest:Hosted::Stage::Digest_Parts(&["other"]),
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

	assert!(!Incremental::Outcomes(Root)
		.iter()
		.any(|Each| Each.Name == "foreign"));

	Scratch::Write::Fn(&Temp.Root, Input_Path, "export const clock = 2;\n");

	let Gate_Changed = Build_Identity(Incremental::Stage_Gate, "SharedGateCheck");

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

	assert!(matches!(
		Gate_Hit.Cache,
		Hosted::Stage::Cache_Status::Hit
	));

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

	assert!(!Incremental::Outcomes(Root)
		.iter()
		.any(|Each| Each.Name == "shared-failing"));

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

	assert!(matches!(
		Rerun.Cache,
		Hosted::Stage::Cache_Status::Hit
	));

	assert!(Incremental::Content_Digest(
		Root,
		"missing",
		"Element/Common/Source/Missing.ts"
	)
	.is_err());
}

#[test]
fn Shard_Run_Delegates_Unchanged_And_DryRun_Without_Spawning() {
	let _Serial = Serial::Fn();

	let Root = Path::new(".");

	let Empty = Plan {
		Mode:Mode::Unchanged,

		Changed:Vec::new(),

		Unmapped:Vec::new(),

		Suites:Vec::new(),

		Notes:Vec::new(),
		Impact:Default::default(),

	};

	let Unchanged = LibraryMaintain::Test::Shard::Run(Root, &Empty, false, false)
		.expect("unchanged shard run");

	assert_eq!(
		Unchanged,
		Summary { Selected:0, Passed:0, Cached:0, Failed:0 }
	);

	let Suites = vec![
		Suite {
			Kind:Kind::Rust,

			Name:String::from("rust:Maintain:Validate"),

			Path:String::from("Element/Maintain/Test/Validate.rs"),

			Package:String::from("Element/Maintain"),

			Package_Name:String::from("Maintain"),

			Target:String::from("Validate"),

			Filters:Vec::new(),

			Negative_Controls:false,

			Reasons:Vec::new(),
		},

		Suite {
			Kind:Kind::Vitest,

			Name:String::from("vitest:Element/Common/tests/SessionScope.test.ts"),

			Path:String::from("Element/Common/tests/SessionScope.test.ts"),

			Package:String::from("Element/Common"),

			Package_Name:String::new(),

			Target:String::new(),

			Filters:vec![String::from(
				"two restarts leave no stale handles, providers or terminal owners",
			)],

			Negative_Controls:false,

			Reasons:Vec::new(),
		},
	];

	let Plan = Plan {
		Mode:Mode::Selected,

		Changed:Vec::new(),

		Unmapped:Vec::new(),

		Suites,

		Notes:Vec::new(),
		Impact:Default::default(),

	};

	let Dry = LibraryMaintain::Test::Shard::Run(Root, &Plan, false, true)
		.expect("dry-run shard run");

	assert_eq!(
		Dry,
		Summary { Selected:2, Passed:2, Cached:0, Failed:0 }
	);
}

#[test]
fn Impact_Run_With_Records_Test_Telemetry_And_Metrics_Verification() {
	let _Serial = Serial::Fn();

	let Temp = Temp("telemetry");

	Write_Manifests(&Temp);

	Scratch::Write::Fn(&Temp.Root, "Element/Maintain/Test/Validate.rs", "// fixture\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Clock.ts", "export const clock = 1;\n");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let _Capture = Capture::Guard::Install();

	Capture::Clear::Fn();

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",
		"Element/Common/Source/Clock.ts",
	);

	let Plan = Plan {
		Mode:Mode::Selected,

		Changed:vec![Suite.Path.clone()],

		Unmapped:Vec::new(),

		Suites:vec![Suite.clone()],

		Notes:Vec::new(),
		Impact:Default::default(),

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
		Summary { Selected:1, Passed:1, Cached:0, Failed:0 }
	);

	let Hit = Impact::Run_With(Root, &Plan, false, false, |_| Ok(()))
		.expect("cached run");

	assert_eq!(
		Hit,
		Summary { Selected:1, Passed:0, Cached:1, Failed:0 }
	);

	let Records = Capture::All::Fn();

	let Impact_Rows:Vec<&Hosted::Stage::Record> = Records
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
		Stages:Records.clone(),

		Test:Some(Test_Selection),

		Outcomes:Incremental::Outcomes(Root),

		Parallel_Lanes:Some(2),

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

	Scratch::Write::Fn(&Temp.Root, "Element/Maintain/Test/Validate.rs", "// fixture\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/Source/Clock.ts", "export const clock = 1;\n");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",
		"Element/Common/Source/Clock.ts",
	);

	let Plan = Plan {
		Mode:Mode::Selected,

		Changed:vec![Suite.Path.clone()],

		Unmapped:Vec::new(),

		Suites:vec![Suite.clone()],

		Notes:Vec::new(),
		Impact:Default::default(),

	};

	// A failed suite records failure telemetry, never caches and persists a
	// failed summary without any recorded test pass outcome.
	Hosted::Stage::Reset();

	let Failed = Impact::Run_With(Root, &Plan, false, false, |_| {
		Err(String::from("boom"))
	});

	assert!(Failed.is_err());

	let Failed_Summary = Summary {
		Selected:1,

		Passed:0,

		Cached:0,

		Failed:1,
	};

	Impact::Emit_Metrics(Root, None, &Plan, &Failed_Summary, false, None)
		.expect("persist failed metrics");

	let Failed_Report = LibraryMaintain::Performance::Metrics::Read_Report(Root)
		.expect("read failed report")
		.expect("stored failed report");

	let Verification = Failed_Report
		.Verification
		.as_ref()
		.expect("failed verification row");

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

	assert_eq!(
		Hit,
		Summary { Selected:1, Passed:0, Cached:1, Failed:0 }
	);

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

	assert!(Lines
		.lines()
		.any(|Each| Each.contains("\"kind\":\"verification\"")));

	assert!(Lines.lines().any(|Each| Each.contains("\"kind\":\"test\"")));

	// Release runs persist the release/full flags and cached-zero summary.
	let Release_Summary = Summary {
		Selected:1,

		Passed:1,

		Cached:0,

		Failed:0,
	};

	Impact::Emit_Metrics(Root, None, &Plan, &Release_Summary, true, None)
		.expect("persist release metrics");

	let Release_Report = LibraryMaintain::Performance::Metrics::Read_Report(Root)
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
		Mode:Mode::Unchanged,

		Changed:Vec::new(),

		Unmapped:Vec::new(),

		Suites:Vec::new(),

		Notes:Vec::new(),
		Impact:Default::default(),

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

	assert!(Still
		.Verification
		.as_ref()
		.expect("preserved verification")
		.Test
		.as_ref()
		.expect("preserved test selection")
		.Release);
}

#[test]
fn Shard_Lanes_Partition_Independent_Vitest_And_TypeScript_Suites() {
	let _Serial = Serial::Fn();

	let Suite_Of = |Kind:Kind, Name:&str, Path:&str| Suite {
		Kind,

		Name:Name.to_string(),

		Path:Path.to_string(),

		Package:match Kind == Kind::Rust {
			true => String::from("Element/Maintain"),

			false => String::from("Element/Common"),
		},

		Package_Name:match Kind == Kind::Rust {
			true => String::from("Maintain"),

			false => String::new(),
		},

		Target:String::new(),

		Filters:Vec::new(),

		Negative_Controls:false,

		Reasons:Vec::new(),
	};

	let Plan = Plan {
		Mode:Mode::Selected,

		Changed:Vec::new(),

		Unmapped:Vec::new(),

		Suites:vec![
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

		Notes:Vec::new(),

		Impact:Default::default(),
	};

	let First = LibraryMaintain::Test::Shard::Lanes(&Plan, 3);

	let Second = LibraryMaintain::Test::Shard::Lanes(&Plan, 3);

	assert_eq!(First, Second);

	assert!(First.len() <= 3);

	assert_eq!(First[0].0, "");

	assert_eq!(First[0].1.len(), 1);

	let mut Names:Vec<String> = First
		.iter()
		.flat_map(|(_, Members)| Members.iter().map(|Each| Each.Name.clone()))
		.collect();

	Names.sort();

	let mut Expected:Vec<String> =
		Plan.Suites.iter().map(|Each| Each.Name.clone()).collect();

	Expected.sort();

	assert_eq!(Names, Expected);

	for (Key, Members) in First.iter().skip(1) {
		assert!(Key.starts_with("lane:"));

		assert!(!Members.is_empty());

		assert!(Members.iter().all(|Each| Each.Kind != Kind::Rust));
	}

	let Index_Of = |Name:&str| {
		Plan.Suites
			.iter()
			.position(|Each| Each.Name == Name)
			.expect("suite")
	};

	let mut Indices:Vec<usize> = First
		.iter()
		.flat_map(|(_, Members)| {
			Members.iter().map(|Each| Index_Of(&Each.Name))
		})
		.collect();

	Indices.sort();

	assert_eq!(Indices, (0..Plan.Suites.len()).collect::<Vec<usize>>());

	let Groups = LibraryMaintain::Test::Shard::Groups(&Plan);

	assert_eq!(LibraryMaintain::Test::Shard::Lanes(&Plan, 1), Groups);

	let Web_Only = Plan {
		Mode:Mode::Selected,

		Changed:Vec::new(),

		Unmapped:Vec::new(),

		Suites:Plan
			.Suites
			.iter()
			.filter(|Each| Each.Kind != Kind::Rust)
			.cloned()
			.collect(),

		Notes:Vec::new(),

		Impact:Default::default(),
	};

	let Lanes = LibraryMaintain::Test::Shard::Lanes(&Web_Only, 2);

	assert_eq!(Lanes.len(), 2);

	assert!(Lanes.iter().all(|(Key, Members)| {
		Key.starts_with("lane:") && !Members.is_empty()
	}));
}

use TestSupport::Stage::Capture;

use TestSupport::{Environment, Scratch, Serial};


#[test]
fn Scenario_Cache_Outcomes_Integrate_With_Shared_Ledger_Metrics_And_Override_Digests() {
	let _Serial = Serial::Fn();

	let Temp = Temp("scenario-cache");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Scratch::Write::Fn(&Temp.Root, 
		"CacheProbe.toml",
		"Schema = \"land.scenario-runner.scenario/1\"\nID = \"cache-probe\"\nTitle = \"Cache probe\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n",
	);

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{\"compilerOptions\":{}}\n");

	let Path = Root.join("CacheProbe.toml");


#[test]
fn Test_Cache_Prune_Heals_Corrupt_Removes_Stale_Suites_And_Invalidates_Cross_Owner() {
	let _Serial = Serial::Fn();

	let Temp = Temp("cache-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let A = TypeScript_Suite("ts:Element/Common/Source/A.ts", "Element/Common/Source/A.ts");

	let B = TypeScript_Suite("ts:Element/Common/Source/B.ts", "Element/Common/Source/B.ts");

	let C = TypeScript_Suite("ts:Element/Common/Source/C.ts", "Element/Common/Source/C.ts");

	Scratch::Write::Fn(Root, "Element/Common/Source/A.ts", "export const a = 1;\n");

	Scratch::Write::Fn(Root, "Element/Common/Source/B.ts", "export const b = 1;\n");

	Scratch::Write::Fn(Root, "Element/Common/Source/C.ts", "export const c = 1;\n");

	assert!(Impact::Record(Root, &A, false));

	assert!(Impact::Record(Root, &B, false));

	assert!(Impact::Record(Root, &C, false));

	std::fs::remove_file(Root.join("Element/Common/Source/C.ts"))
		.expect("remove suite C file");

	// A corrupt marker with an invalid output row in the verification namespace.
	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Corrupt = Hosted::Stage::Cache::Identity::New(
		"maintain-test",

		"corrupt-slot",

		"corrupt-generator",
	)
	.With_Input("corrupt-input")
	.With_Configuration("corrupt-config");

	let Corrupt_Outputs = vec![Hosted::Stage::Cache::Output {
		At:String::from("derivation:Bad#Output"),

		Digest:Hosted::Stage::Digest_Parts(&["bad"]),
	}];

	let Corrupt_Digest = Hosted::Stage::Cache::Digest_Outputs(&Corrupt_Outputs);

	let Corrupt_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",
		&Corrupt,
		&Corrupt_Digest,
		Corrupt_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Corrupt,
		&Corrupt_Marker,
	));

	// A scenario slot whose content-addressed report object is missing.
	Scratch::Write::Fn(
		Root,
		"GcProbe.toml",
		"Schema = \"land.scenario-runner.scenario/1\"\nID = \"cache-gc\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n",
	);

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Probe_Str = Root.join("GcProbe.toml").to_str().expect("probe path").to_string();

	let First = ::Scenario::Runner::Run(Root, &Probe_Str, false, &Overrides)
		.expect("scenario run");

	let Bytes = ::Scenario::Cache::Encode(&First);

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	let Object = Hosted::Stage::Cache::Object_Path(&Manager, &Digest)
		.expect("object path");

	std::fs::remove_file(&Object).expect("remove report object");

	Hosted::Stage::Reset();

	let Report = LibraryMaintain::Test::Cache::Prune(
		Root,
		"Maintain.Test",
		None,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Report.Scanned >= 5);

	assert_eq!(Report.Kept, 2);

	assert!(Report.Pruned >= 1);

	assert!(Report.Corrupt >= 2);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Summary().contains("cache-prune"));

	assert_eq!(
		Report.To_JSON()["schema"],
		"Land.TestCachePrune/1"
	);

	assert!(Impact::Cached(Root, &A, false));

	assert!(Impact::Cached(Root, &B, false));

	assert!(!Impact::Cached(Root, &C, false));

	assert!(!Incremental::Outcomes(Root)
		.iter()
		.any(|Each| Each.Name == "scenario:cache-gc"));

	assert!(Hosted::Stage::Read().iter().any(|Each| {
		Each.Stage == "Maintain.Test.CachePrune"
			&& Each.Changed
			&& Each.Success
	}));

	// Corruption healing: the evicted scenario re-records a verified pass.
	let Again = ::Scenario::Runner::Run(Root, &Probe_Str, false, &Overrides)
		.expect("healed scenario run");

	assert_eq!(Again.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Name == "scenario:cache-gc" && Each.Passed
	}));

	// Bounded entry cap keeps the newest entries and prunes the oldest.
	let D = TypeScript_Suite("ts:Element/Common/Source/D.ts", "Element/Common/Source/D.ts");

	let E = TypeScript_Suite("ts:Element/Common/Source/E.ts", "Element/Common/Source/E.ts");

	Scratch::Write::Fn(Root, "Element/Common/Source/D.ts", "export const d = 1;\n");

	Scratch::Write::Fn(Root, "Element/Common/Source/E.ts", "export const e = 1;\n");

	assert!(Impact::Record(Root, &D, false));

	assert!(Impact::Record(Root, &E, false));

	let Bounded = LibraryMaintain::Test::Cache::Prune(Root, "Maintain.Test", None, 2);

	assert_eq!(Bounded.Kept, 2);

	assert!(Bounded.Pruned >= 1);

	// Explicit Keep prunes every other slot in the namespace.
	let F = TypeScript_Suite("ts:Element/Common/Source/F.ts", "Element/Common/Source/F.ts");

	Scratch::Write::Fn(Root, "Element/Common/Source/F.ts", "export const f = 1;\n");

	assert!(Impact::Record(Root, &F, false));

	let Keep = vec![F.Name.clone()];

	let Kept = LibraryMaintain::Test::Cache::Prune(
		Root,
		"Maintain.Test",
		Some(&Keep),
		64,
	);

	assert_eq!(Kept.Kept, 1);

	assert!(Impact::Cached(Root, &F, false));

	// Cross-owner metadata changes invalidate; unrelated paths do not.
	assert!(!LibraryMaintain::Test::Cache::Cross_Owner_Changed(&[
		String::from("Element/Common/Source/F.ts"),
	]));

	assert!(LibraryMaintain::Test::Cache::Cross_Owner_Changed(&[
		String::from("Element/Maintain/Configuration/Source/Registry.rs"),
	]));

	assert!(LibraryMaintain::Test::Cache::Cross_Owner_Changed(&[
		String::from("Element/Maintain/Configuration/Source/Ownership/Contract.rs"),
	]));

	assert!(LibraryMaintain::Test::Cache::Cross_Owner_Changed(&[
		String::from("Element/Maintain/Configuration/Source/Template.rs"),
	]));

	assert_eq!(
		LibraryMaintain::Test::Cache::Invalidate_Cross_Owner(
			Root,
			&[String::from("Element/Common/Source/F.ts")],
		),
		0
	);

	assert!(Impact::Cached(Root, &F, false));

	assert!(LibraryMaintain::Test::Cache::Invalidate_Cross_Owner(
		Root,
		&[String::from("Element/Maintain/Configuration/Source/Registry.rs")],
	) >= 1);

	assert!(!Impact::Cached(Root, &F, false));

	assert!(Incremental::Outcomes(Root).is_empty());

	assert!(Impact::Record(Root, &F, false));

	assert!(Impact::Cached(Root, &F, false));

	// Impact::Run applies cross-owner invalidation before using the cache.
	let Plan_Cross = Plan {
		Mode:Mode::Selected,

		Changed:vec![String::from(
			"Element/Maintain/Configuration/Source/Registry.rs",
		)],

		Unmapped:Vec::new(),

		Suites:Vec::new(),

		Notes:Vec::new(),

		Impact:Default::default(),
	};

	let Outcome = Impact::Run(Root, &Plan_Cross, false, false)
		.expect("impact run");

	assert_eq!(Outcome.Selected, 0);

	assert!(!Impact::Cached(Root, &F, false));

	assert!(Impact::Record(Root, &F, false));

	let Plan_Source = Plan {
		Mode:Mode::Selected,

		Changed:vec![String::from("Element/Common/Source/F.ts")],

		Unmapped:Vec::new(),

		Suites:Vec::new(),

		Notes:Vec::new(),

		Impact:Default::default(),
	};

	let _ = Impact::Run(Root, &Plan_Source, false, false).expect("source run");

	assert!(Impact::Cached(Root, &F, false));
}
