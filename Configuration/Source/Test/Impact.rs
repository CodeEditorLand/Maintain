//! # Test::Impact: incremental test selection and cached pass outcomes
//!
//! ## Contract
//!
//! - `Build(<LandRoot>, <Request>) -> Result<Plan, String>` selects only the
//!   test suites affected by the requested change-impact inputs, delegating
//!   every mapping decision to the existing `Validate::Select::Build` owner:
//!   - `Request`: `Changed` (git working-tree changes), `Affected` (explicit
//!     changed files), `Changed_Files` (an already-scanned changed-file set;
//!     `Some(empty)` is the unchanged case and is used by deterministic tests
//!     and watchers without git), `Owners` (`Registry::Owners` names),
//!     `Generators` (generation-ledger ids), `Shards` (`Store::Shard` names),
//!     `Full` and `Release`.
//!   - No selection input, `Full`, or `Release` selects the complete suite
//!     (`Mode::Full`): the full Rust crate suite, every workspace package
//!     vitest suite and every package TypeScript project check. Release and
//!     full runs never narrow and never read or write the outcome cache.
//!   - `Select::Mode::Unchanged` (no changed files) returns `Mode::Unchanged`
//!     with no suite; nothing is run and nothing is cached.
//!   - `Select::Mode::Full_Fallback` (any unmapped changed file) returns
//!     `Mode::Full` with the unmapped list preserved: an unknown-affected
//!     change is never narrowed away.
//!   - `Select::Mode::Selected` maps the selected matrix anchors to suites:
//!     - `Unit_Tests` anchors `<path>#<name>` resolve their Cargo package from
//!       the nearest ancestor `Cargo.toml` (authoritative `[package].name` and
//!       `[[test]]` name/path rows); a declared integration target runs `--test
//!       <Target>` with the selected test names as filters, a library module
//!       anchor runs `--lib` with the selected test names as filters.
//!     - `Vitest_Tests` anchors `<path>#<title>` group by test file and package
//!       root; the suite runs the selected file with `--testNamePattern` built
//!       from the selected titles (`Test::Run::Title_Pattern`: escaped literal
//!       alternation), so only the affected titles are selected.
//!     - TypeScript checks cover every changed script file (selected through
//!       `Select::Changed` and `Generator::TypeCheck::Is_Script`) and every
//!       explicitly selected owner whose root carries a `tsconfig.json`; each
//!       check runs through the shared `Generator::TypeCheck::Fn` owner.
//!   - Negative controls: every unit-test and vitest negative control the
//!     matrix row declares is selected by `Select::Expand_Row`; suites that
//!     contain one are marked `Negative_Controls` and always execute without
//!     reading or writing the pass-outcome cache.
//! - `Run(<LandRoot>, <Plan>, <Check>, <DryRun>) -> Result<Summary, String>`:
//!   executes every selected suite through the existing `Test::Run` owners
//!   (`Fn` for the full crate run, `Run_Rust`, `Run_Vitest`, `Run_TypeCheck`).
//!   In `Mode::Selected` a suite's passing outcome is probed and recorded
//!   through the single shared verification-outcome owner
//!   `Validate::Incremental` (stage `Maintain.Test`, namespace `maintain-test`,
//!   `Hosted::Stage::Cache::Manager_Of(Root)`), keyed by:
//!   - the test digest: suite kind, name, path, target and filters folded into
//!     `Validate::Incremental::Generator_Digest`'s semantic generator slot;
//!   - the input digest: the test file/project row of
//!     `Generator::Provenance::Digest::Declared::Input::Fn`; for TypeScript checks the
//!     nearest ancestor `tsconfig.json` row is folded in as the project digest,
//!     so changing the script file, its tsconfig or adding a tsconfig where
//!     none existed invalidates the cached typecheck;
//!   - the owner digest: the package/owner tree row of
//!     `Generator::Provenance::Digest::Declared::Input::Fn`;
//!   - the configuration digest: kind, check mode and filters through
//!     `Validate::Incremental::Configuration_Digest`.
//!   A cache hit skips only a prior pass on the exact same digests; a miss
//!   runs the suite and records only a passing outcome. A failing outcome is
//!   never recorded, so the next run always re-runs it. A suite whose input
//!   cannot be fingerprinted is never cached and always runs.
//! - `Execute(<LandRoot>, <Suite>, <Check>, <DryRun>)` runs one suite through
//!   the shared `Test::Run` owners; parallel shard runners reuse it.
//! - `Emit_Metrics(<LandRoot>, <Selection>, <Plan>, <Summary>, <Release>,
//!   <Parallel_Lanes>)`: persists the unified `Performance::Metrics` report for
//!   one selected test plan and run summary through `Emit::Verification::Fn`
//!   (shared verification ledger outcomes included); unchanged plans persist
//!   nothing. `Record_Telemetry` writes each suite run into the `Maintain.Test`
//!   stage rows that metrics aggregates; Watch and the Maintain Test CLI call
//!   it after non-dry runs.
//! - `Run_With(<LandRoot>, <Plan>, <Check>, <DryRun>, <Run_Suite>)` is the same
//!   runner with the per-suite execution function injected; tests use it to
//!   prove pass caching, failed-outcome invalidation and negative-control
//!   bypass without spawning a toolchain. It executes each suite through the
//!   shared `Validate::Incremental::Run_Outcome` probe/body/record path and
//!   `Identity` resolves its content rows through
//!   `Validate::Incremental::Content_Digest`, so Gate, Validate and Test share
//!   one outcome-cache owner, one `Hosted::Stage::Cache` ledger and the
//!   `Validate::Incremental::Outcomes` read-only view across stages.
//! - `Plan::To_JSON` (`Land.TestImpact/1`) and `Plan::Print` emit the
//!   deterministic selection plan including the full impact closure; `Print`
//!   emits `impact-owner` lines for `Impact.Owners` through
//!   `Impact_Owner_Lines`; `Plan` lists suites in kind/name order.
//! - `MUST NOT` weaken a selected check: `Full`, `Full_Fallback`, uncacheable
//!   identities, changed digests, failed outcomes and negative controls always
//!   execute the existing runner body.
//!
//! ## Limits
//!
//! - Selection is metadata reading plus the optional read-only git status of
//!   `Validate::Select`; `Build` never executes a test.
//! - Vitest title selection is an escaped literal alternation passed to
//!   `--testNamePattern`; a title that contains another selected title may
//!   execute that overlapping test too, but a selected title is never skipped
//!   and the full/release suite passes no title pattern.
//! - TypeScript checks type-check each changed script file separately and an
//!   owner project directory as a whole; project checks require a
//!   `tsconfig.json` at the owner root.
//! - The owner digest covers the whole package/owner tree, so any change in
//!   that tree invalidates its cached test outcomes conservatively; the cache
//!   never trades correctness for a narrower digest.

/// Schema tag of the serialized test-impact plan.
pub const Schema: &str = "Land.TestImpact/1";

/// Semantic stage id of cached test outcomes.
pub const Stage: &str = "Maintain.Test";

/// The selection inputs of one incremental test run.
#[derive(Debug, Clone, Default)]
pub struct Request {
	/// Include uncommitted git working-tree changes across nested submodules.
	pub Changed: bool,

	/// Explicit changed paths, Land-root relative or absolute under the root.
	pub Affected: Vec<String>,

	/// Already-scanned changed files; `Some(empty)` means unchanged.
	pub Changed_Files: Option<Vec<String>>,

	/// `Registry::Owners` names whose tests are selected.
	pub Owners: Vec<String>,

	/// Generation-ledger ids whose tests are selected.
	pub Generators: Vec<String>,

	/// `Store::Shard` names whose knowledge-shard tests are selected.
	pub Shards: Vec<String>,

	/// Run the complete suite and never narrow.
	pub Full: bool,

	/// Run the complete release suite and never cache.
	pub Release: bool,
}

impl Request {
	/// Whether any explicit selection input was supplied.
	pub fn Explicit(&self) -> bool {
		self.Changed
			|| self.Changed_Files.is_some()
			|| !self.Affected.is_empty()
			|| !self.Owners.is_empty()
			|| !self.Generators.is_empty()
			|| !self.Shards.is_empty()
	}

	/// Whether the complete suite is requested.
	pub fn Complete(&self) -> bool {
		self.Full || self.Release || !self.Explicit()
	}
}

/// How the test-impact plan was produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
	/// The complete suite (release, explicit full, no filter or fallback).
	Full,

	/// Metadata-declared affected suites only.
	Selected,

	/// No changed files were found; no suite is impacted.
	Unchanged,
}

impl Mode {
	/// The lower-case wire spelling.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Full => "full",

			Self::Selected => "selected",

			Self::Unchanged => "unchanged",
		}
	}
}

/// The kind of one selected suite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
	/// A Rust Cargo test target or library test module.
	Rust,

	/// A vitest test file inside one workspace package.
	Vitest,

	/// A TypeScript file or project type check.
	TypeScript,
}

impl Kind {
	/// The lower-case wire spelling.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Rust => "rust",

			Self::Vitest => "vitest",

			Self::TypeScript => "typescript",
		}
	}
}

/// One selected test suite with its cache identity inputs and reasons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suite {
	/// Rust, vitest or TypeScript check.
	pub Kind: Kind,

	/// Deterministic cache slot and plan key.
	pub Name: String,

	/// Test file, project directory or script path (Land-root relative).
	pub Path: String,

	/// Package or owner root directory.
	pub Package: String,

	/// Cargo package name; empty for vitest and TypeScript suites.
	pub Package_Name: String,

	/// Cargo integration test target name; empty for the library target.
	pub Target: String,

	/// Selected Rust test names or vitest titles.
	pub Filters: Vec<String>,

	/// Whether the suite contains a matrix negative control.
	pub Negative_Controls: bool,

	/// Deterministic reasons the suite is selected.
	pub Reasons: Vec<String>,
}

/// One deterministic test-impact plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
	/// How the plan was produced.
	pub Mode: Mode,

	/// Sorted changed files the plan is based on.
	pub Changed: Vec<String>,

	/// Changed files no metadata row maps; non-empty only in fallback mode.
	pub Unmapped: Vec<String>,

	/// Selected suites in kind/name order.
	pub Suites: Vec<Suite>,

	/// The impact closure (fact families, producers, artifacts, stages,
	/// shards, owners, cross-owner/cross-shard invalidation and reasons) for
	/// the changed inputs.
	pub Impact: crate::Validate::Impact::Closure,

	/// Plan notes (fallback, full and unchanged explanations).
	pub Notes: Vec<String>,
}

impl Plan {
	/// The serialized plan (`Land.TestImpact/1`).
	pub fn To_JSON(&self) -> serde_json::Value {
		let Suites: Vec<serde_json::Value> = self
			.Suites
			.iter()
			.map(|Each| {
				serde_json::json!({
					"filters": Each.Filters,
					"kind": Each.Kind.Label(),
					"name": Each.Name,
					"negative_controls": Each.Negative_Controls,
					"package": Each.Package,
					"package_name": Each.Package_Name,
					"path": Each.Path,
					"reasons": Each.Reasons,
					"target": Each.Target,
				})
			})
			.collect();

		serde_json::json!({
			"changed": self.Changed,
			"impact": self.Impact.To_JSON(),
			"mode": self.Mode.Label(),
			"notes": self.Notes,
			"schema": Schema,
			"suites": Suites,
			"unmapped": self.Unmapped,
		})
	}

	/// Deterministic `impact-owner` lines for this plan's impact closure.
	pub fn Impact_Owner_Lines(&self) -> Vec<String> {
		self.Impact
			.Owners
			.iter()
			.map(|Owner| format!("TEST-IMPACT  impact-owner {Owner}"))
			.collect()
	}

	/// Print the plan as deterministic `TEST-IMPACT` lines.
	pub fn Print(&self, Quiet: bool) {
		let Rust =
			self.Suites.iter().filter(|Each| Each.Kind == Kind::Rust).count();

		let Vitest =
			self.Suites.iter().filter(|Each| Each.Kind == Kind::Vitest).count();

		let TypeScript = self
			.Suites
			.iter()
			.filter(|Each| Each.Kind == Kind::TypeScript)
			.count();

		println!(
			"TEST-IMPACT  mode={} changed={} unmapped={} suites={} rust={} vitest={} typescript={}",
			self.Mode.Label(),
			self.Changed.len(),
			self.Unmapped.len(),
			self.Suites.len(),
			Rust,
			Vitest,
			TypeScript
		);

		if Quiet {
			return;
		}

		for Note in &self.Notes {
			println!("TEST-IMPACT  note :: {Note}");
		}

		for Line in self.Impact_Owner_Lines() {
			println!("{Line}");
		}

		for Family in &self.Impact.Fact_Families {
			println!("TEST-IMPACT  fact-family {Family}");
		}

		for Producer in &self.Impact.Producers {
			println!("TEST-IMPACT  producer {Producer}");
		}

		for Artifact in &self.Impact.Artifacts {
			println!("TEST-IMPACT  artifact {Artifact}");
		}

		for Stage_Name in &self.Impact.Stages {
			println!("TEST-IMPACT  stage {Stage_Name}");
		}

		for Shard in &self.Impact.Shards {
			println!("TEST-IMPACT  shard {Shard}");
		}

		for Edge in &self.Impact.Cross_Owner {
			println!(
				"TEST-IMPACT  cross-owner {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			);
		}

		for Edge in &self.Impact.Cross_Shard {
			println!(
				"TEST-IMPACT  cross-shard {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			);
		}

		for Reason in &self.Impact.Reasons {
			println!("TEST-IMPACT  reason {Reason}");
		}

		for Suite in &self.Suites {
			println!(
				"TEST-IMPACT  {} {} :: filters={} negative-controls={} :: {}",
				Suite.Kind.Label(),
				Suite.Name,
				Suite.Filters.join(","),
				Suite.Negative_Controls,
				Suite.Reasons.join("; ")
			);
		}
	}
}

/// Counts of one incremental test run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Summary {
	/// Selected suites in the plan.
	pub Selected: usize,

	/// Suites that ran and passed.
	pub Passed: usize,

	/// Suites skipped because a verified pass outcome was cached.
	pub Cached: usize,

	/// Suites that failed (the run stops at the first failure).
	pub Failed: usize,
}

// Canonical Container kind for one incremental test request (`Body = Request`).
Common::Define_Notice_Kind!(
	TestImpactRequestKind,
	"TestImpactRequest",
	Request
);

/// Canonical Container row for one incremental test request.
pub type TestImpactRequest = Common::Notice::Row<TestImpactRequestKind>;

// Canonical Container kind for one selected test suite (`Body = Suite`).
Common::Define_Notice_Kind!(TestImpactSuiteKind, "TestImpactSuite", Suite);

/// Canonical Container row for one selected test suite.
pub type TestImpactSuite = Common::Notice::Row<TestImpactSuiteKind>;

// Canonical Container kind for one deterministic test-impact plan (`Body =
// Plan`).
Common::Define_Notice_Kind!(TestImpactPlanKind, "TestImpactPlan", Plan);

/// Canonical Container row for one deterministic test-impact plan.
pub type TestImpactPlan = Common::Notice::Row<TestImpactPlanKind>;

// Canonical Container kind for one incremental test run summary (`Body =
// Summary`).
Common::Define_Notice_Kind!(
	TestImpactSummaryKind,
	"TestImpactSummary",
	Summary
);

/// Canonical Container row for one incremental test run summary.
pub type TestImpactSummary = Common::Notice::Row<TestImpactSummaryKind>;

impl Summary {
	/// Projects the run counters into the canonical Container measurement (`1
	/// Container = 1 C`).
	pub fn Measure(&self) -> Common::Notice::ContainerMeasure {
		let Selected =
			Common::Notice::ContainerCount::New(self.Selected as u64);

		let Passed = Common::Notice::ContainerCount::New(self.Passed as u64);

		let Failed = Common::Notice::ContainerCount::New(self.Failed as u64);

		let mut Measure = Common::Notice::ContainerMeasure::New();

		Measure.Unit = Common::Notice::ContainerUnit;

		Measure.Count = Selected;

		Measure.Coverage =
			Common::Notice::ContainerRatio::Coverage(Passed, Selected);

		Measure.Fulfillment =
			Common::Notice::ContainerRatio::Fulfillment(Passed, Selected);

		Measure.Support_Score = Common::Notice::ContainerScore::New(
			if Selected.0 == 0 {
				0.0
			} else {
				(Passed.0 as f64 / Selected.0 as f64) * 100.0
			},
			Common::Notice::ContainerWeight::New(Selected.0),
		);

		Measure.Disabled = Failed;

		Measure
	}
}

impl Plan {
	/// Wraps this plan body as the canonical `TestImpactPlan` Container row.
	pub fn As_Container(&self, ID: &str) -> TestImpactPlan {
		TestImpactPlan::From_Body(ID.to_string(), self.clone())
	}
}

impl Summary {
	/// Wraps this summary body as the canonical `TestImpactSummary` Container
	/// row.
	pub fn As_Container(&self, ID: &str) -> TestImpactSummary {
		TestImpactSummary::From_Body(ID.to_string(), *self)
	}
}

/// Build the deterministic incremental test plan for `Request` against `Root`.
///
/// # Errors
///
/// Returns `Err` when the impact selection fails (unknown owner/generator,
/// failed changed-file discovery) or when a selected Rust test anchor has no
/// resolvable Cargo package/target.
pub fn Build(Root: &Path, Request: &Request) -> Result<Plan, String> {
	if Request.Full || Request.Release {
		let Reason = match Request.Release {
			true => {
				String::from("release run: the complete test suite is selected")
			},

			false => {
				String::from(
					"full test suite requested: --Full selects the complete suite",
				)
			},
		};

		return Ok(Full_Plan(
			Root,
			Mode::Full,
			Vec::new(),
			Vec::new(),
			&[Reason],
		));
	}

	if !Request.Explicit() {
		let Reason = String::from(
			"full test suite requested: no --Changed, --Affected, --Owner, --Generator, --Shard or --Full filter",
		);

		return Ok(Full_Plan(
			Root,
			Mode::Full,
			Vec::new(),
			Vec::new(),
			&[Reason],
		));
	}

	if let Some(Files) = &Request.Changed_Files {
		if Files.is_empty()
			&& Request.Affected.is_empty()
			&& Request.Owners.is_empty()
			&& Request.Generators.is_empty()
			&& Request.Shards.is_empty()
		{
			return Ok(Plan {
				Mode: Mode::Unchanged,

				Changed: Vec::new(),

				Unmapped: Vec::new(),

				Suites: Vec::new(),

				Impact: crate::Validate::Impact::Closure::Empty(
					Select::Mode::Unchanged,
				),

				Notes: vec![String::from(
					"no changed files were found; no test suite is impacted",
				)],
			});
		}
	}

	let mut Affected = Request.Affected.clone();

	if let Some(Files) = &Request.Changed_Files {
		for File in Files {
			if !Affected.iter().any(|Each| Each == File) {
				Affected.push(File.clone());
			}
		}
	}

	let Selection = Select::Request {
		Changed: Request.Changed && Request.Changed_Files.is_none(),

		Affected,

		Owners: Request.Owners.clone(),

		Generators: Request.Generators.clone(),

		Shards: Request.Shards.clone(),
	};

	let Selected = Select::Build(Root, &Selection)?;

	match Selected.Mode {
		Select::Mode::Unchanged => {
			Ok(Plan {
				Mode: Mode::Unchanged,

				Changed: Selected.Changed,

				Unmapped: Vec::new(),

				Suites: Vec::new(),

				Impact: crate::Validate::Impact::Closure::Empty(
					Select::Mode::Unchanged,
				),

				Notes: Selected.Notes,
			})
		},

		Select::Mode::Full | Select::Mode::Full_Fallback => {
			let mut Reasons = Selected.Notes.clone();

			if Reasons.is_empty() {
				Reasons.push(String::from("full matrix fallback"));
			}

			let mut Out = Full_Plan(
				Root,
				Mode::Full,
				Selected.Changed.clone(),
				Selected.Unmapped.clone(),
				&Reasons,
			);

			Out.Impact =
				crate::Validate::Impact::Query_Plan(Root, &Selected)?.Closure();

			for Note in &Selected.Notes {
				if !Out.Notes.contains(Note) {
					Out.Notes.push(Note.clone());
				}
			}

			Ok(Out)
		},

		Select::Mode::Selected => Selected_Plan(Root, &Selected, Request),
	}
}

fn Full_Plan(
	Root: &Path,

	Mode: Mode,

	Changed: Vec<String>,

	Unmapped: Vec<String>,

	Reasons: &[String],
) -> Plan {
	let mut Suites: Vec<Suite> = Vec::new();

	Suites.push(Suite {
		Kind: Kind::Rust,

		Name: String::from("rust:full"),

		Path: String::from("Element/Maintain"),

		Package: String::from("Element/Maintain"),

		Package_Name: String::from("Maintain"),

		Target: String::new(),

		Filters: Vec::new(),

		Negative_Controls: true,

		Reasons: Reasons.to_vec(),
	});

	for Package in Full_Vitest_Packages(Root) {
		Suites.push(Suite {
			Kind: Kind::Vitest,

			Name: format!("vitest-full:{Package}"),

			Path: String::new(),

			Package: Package.clone(),

			Package_Name: String::new(),

			Target: String::new(),

			Filters: Vec::new(),

			Negative_Controls: true,

			Reasons: Reasons.to_vec(),
		});
	}

	for Package in Full_TypeScript_Packages(Root) {
		Suites.push(Suite {
			Kind: Kind::TypeScript,

			Name: format!("ts-project:{Package}"),

			Path: Package.clone(),

			Package: Package.clone(),

			Package_Name: String::new(),

			Target: String::new(),

			Filters: Vec::new(),

			Negative_Controls: true,

			Reasons: Reasons.to_vec(),
		});
	}

	Plan {
		Mode,

		Changed,

		Unmapped,

		Suites,

		Impact: crate::Validate::Impact::Closure::Empty(Select::Mode::Full),

		Notes: Reasons.to_vec(),
	}
}

fn Selected_Plan(
	Root: &Path,

	Selected: &Select::Plan,

	Request: &Request,
) -> Result<Plan, String> {
	let mut Suites: BBTreeMap<String, Suite> = BBTreeMap::new();

	for Anchor in &Selected.Unit_Tests {
		let Some((Path, Name)) = Anchor.Name.split_once('#') else {
			return Err(format!(
				"selected unit test anchor `{}` has no `#` separator",
				Anchor.Name
			));
		};

		let (Package, Package_Name, Target) = Rust_Location(Root, Path)?;

		let Suite_Name = match Target.is_empty() {
			true => format!("rust-lib:{Package_Name}:{Path}"),

			false => format!("rust:{Package_Name}:{Target}"),
		};

		let Entry = Suites.entry(Suite_Name.clone()).or_insert_with(|| {
			Suite {
				Kind: Kind::Rust,

				Name: Suite_Name.clone(),

				Path: Path.to_string(),

				Package: Package.clone(),

				Package_Name: Package_Name.clone(),

				Target: Target.clone(),

				Filters: Vec::new(),

				Negative_Controls: false,

				Reasons: Vec::new(),
			}
		});

		if !Entry.Filters.iter().any(|Each| Each == Name) {
			Entry.Filters.push(Name.to_string());
		}

		if Is_Negative_Control(&Anchor.Name, true) {
			Entry.Negative_Controls = true;
		}

		for Reason in &Anchor.Reasons {
			if !Entry.Reasons.contains(Reason) {
				Entry.Reasons.push(Reason.clone());
			}
		}
	}

	for Anchor in &Selected.Vitest_Tests {
		let Some((Path, Name)) = Anchor.Name.split_once('#') else {
			return Err(format!(
				"selected vitest anchor `{}` has no `#` separator",
				Anchor.Name
			));
		};

		let Package = Owner_Root_Of(Path);

		if Package.is_empty() {
			return Err(format!(
				"selected vitest anchor `{}` has no package root",
				Anchor.Name
			));
		}

		let Suite_Name = format!("vitest:{Path}");

		let Entry = Suites.entry(Suite_Name.clone()).or_insert_with(|| {
			Suite {
				Kind: Kind::Vitest,

				Name: Suite_Name.clone(),

				Path: Path.to_string(),

				Package: Package.clone(),

				Package_Name: String::new(),

				Target: String::new(),

				Filters: Vec::new(),

				Negative_Controls: false,

				Reasons: Vec::new(),
			}
		});

		if !Entry.Filters.iter().any(|Each| Each == Name) {
			Entry.Filters.push(Name.to_string());
		}

		if Is_Negative_Control(&Anchor.Name, false) {
			Entry.Negative_Controls = true;
		}

		for Reason in &Anchor.Reasons {
			if !Entry.Reasons.contains(Reason) {
				Entry.Reasons.push(Reason.clone());
			}
		}
	}

	for File in &Selected.Changed {
		if !::Generator::TypeCheck::Is_Script(Path::new(File)) {
			continue;
		}

		let Package = Owner_Root_Of(File);

		if Package.is_empty() {
			continue;
		}

		let Suite_Name = format!("ts:{File}");

		Suites.entry(Suite_Name.clone()).or_insert_with(|| {
			Suite {
				Kind: Kind::TypeScript,

				Name: Suite_Name.clone(),

				Path: File.clone(),

				Package: Package.clone(),

				Package_Name: String::new(),

				Target: String::new(),

				Filters: Vec::new(),

				Negative_Controls: false,

				Reasons: vec![format!("changed script file {File}")],
			}
		});
	}

	for Name in &Request.Owners {
		let Some(Owner) = ::GeneratorRegistry::Owner::Owners::Fn()
			.iter()
			.find(|Each| Each.Name == Name.as_str())
		else {
			continue;
		};

		if !Root.join(Owner.Root).join("tsconfig.json").is_file() {
			continue;
		}

		let Suite_Name = format!("ts-project:{}", Owner.Root);

		Suites.entry(Suite_Name.clone()).or_insert_with(|| {
			Suite {
				Kind: Kind::TypeScript,

				Name: Suite_Name.clone(),

				Path: Owner.Root.to_string(),

				Package: Owner.Root.to_string(),

				Package_Name: String::new(),

				Target: String::new(),

				Filters: Vec::new(),

				Negative_Controls: false,

				Reasons: vec![format!(
					"owner {Name} owns TypeScript project {}",
					Owner.Root
				)],
			}
		});
	}

	let mut List: Vec<Suite> = Suites.into_values().collect();

	List.sort_by(|Left, Right| {
		Left.Kind.cmp(&Right.Kind).then_with(|| Left.Name.cmp(&Right.Name))
	});

	let Impact = crate::Validate::Impact::Query_Plan(Root, Selected)?.Closure();

	Ok(Plan {
		Mode: Mode::Selected,

		Changed: Selected.Changed.clone(),

		Unmapped: Vec::new(),

		Suites: List,

		Impact,

		Notes: Selected.Notes.clone(),
	})
}

fn Full_Vitest_Packages(Root: &Path) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let Ok(Entries) = std::fs::read_dir(Root.join("Element")) else {
		return Out;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if !Path.is_dir() {
			continue;
		}

		let Some(Name) =
			Entry.file_name().to_str().map(|Name| Name.to_string())
		else {
			continue;
		};

		let Ok(Handle) = std::fs::File::open(Path.join("package.json")) else {
			continue;
		};

		let mut Found = false;

		let mut Valid = true;

		for Line in std::io::BufReader::new(Handle).lines() {
			match Line {
				Ok(Line) => {
					if Line.contains("\"vitest\"") {
						Found = true;
					}
				},

				Err(_) => {
					Valid = false;

					break;
				},
			}
		}

		if Valid && Found {
			Out.push(format!("Element/{Name}"));
		}
	}

	Out.sort();

	Out
}

fn Full_TypeScript_Packages(Root: &Path) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let Ok(Entries) = std::fs::read_dir(Root.join("Element")) else {
		return Out;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if !Path.is_dir() {
			continue;
		}

		let Some(Name) =
			Entry.file_name().to_str().map(|Name| Name.to_string())
		else {
			continue;
		};

		if Path.join("tsconfig.json").is_file() {
			Out.push(format!("Element/{Name}"));
		}
	}

	Out.sort();

	Out
}

fn Is_Negative_Control(Anchor: &str, Unit: bool) -> bool {
	for Row in ::VerificationMatrix::Registry::Rows() {
		for Control in Row.Negative_Controls {
			if Matches_Control(Control, Anchor, Unit) {
				return true;
			}
		}

		for Probe in Row.Packaged_Probes {
			for Control in Probe.Negative_Controls {
				if Matches_Control(Control, Anchor, Unit) {
					return true;
				}
			}
		}
	}

	false
}

fn Matches_Control(
	Control: &::VerificationMatrix::Model::Negative_Control,

	Anchor: &str,

	Unit: bool,
) -> bool {
	use ::VerificationMatrix::Model::Control_Kind;

	let Kind_Matches = match Unit {
		true => Control.Kind == Control_Kind::Unit_Test,

		false => Control.Kind == Control_Kind::Vitest_Test,
	};

	Kind_Matches && Control.Reference == Anchor
}

fn Owner_Root_Of(Path: &str) -> String {
	for Owner in ::GeneratorRegistry::Owner::Owners::Fn() {
		if Path == Owner.Root || Path.starts_with(&format!("{}/", Owner.Root)) {
			return Owner.Root.to_string();
		}
	}

	let Parts: Vec<&str> = Path.split('/').collect();

	match (Parts.first(), Parts.get(1)) {
		(Some(First), Some(Second))
			if *First == "Element" || *First == "Substrate" =>
		{
			format!("{First}/{Second}")
		},

		(Some(First), _) => (*First).to_string(),

		_ => String::new(),
	}
}

fn Read_Manifest(
	Root: &Path,

	Package_Dir: &str,
) -> Result<(String, BBTreeMap<String, String>), String> {
	let At = Root.join(Package_Dir).join("Cargo.toml");

	let Text = Hosted::Scan::File::Text(&At)
		.map_err(|Why| format!("cannot read {}: {Why}", At.display()))?;

	let Value: toml::Value = toml::from_str(&Text)
		.map_err(|Why| format!("cannot parse {}: {Why}", At.display()))?;

	let Name = Value
		.get("package")
		.and_then(|Each| Each.get("name"))
		.and_then(toml::Value::as_str)
		.unwrap_or("");

	if Name.is_empty() {
		return Err(format!("{} has no [package].name", At.display()));
	}

	let mut Tests: BBTreeMap<String, String> = BBTreeMap::new();

	if let Some(Entries) = Value.get("test").and_then(toml::Value::as_array) {
		for Entry in Entries {
			let Path = Entry.get("path").and_then(toml::Value::as_str);

			let Target = Entry.get("name").and_then(toml::Value::as_str);

			if let (Some(Path), Some(Target)) = (Path, Target) {
				Tests.insert(
					Path.trim_start_matches("./").to_string(),
					Target.to_string(),
				);
			}
		}
	}

	Ok((Name.to_string(), Tests))
}

fn Package_Dir_Of(Root: &Path, Test_Path: &str) -> Result<String, String> {
	let Parts: Vec<&str> = Test_Path.split('/').collect();

	let mut Index = Parts.len().saturating_sub(1);

	while Index > 0 {
		let Candidate = Parts[..Index].join("/");

		if Root.join(&Candidate).join("Cargo.toml").is_file() {
			return Ok(Candidate);
		}

		Index -= 1;
	}

	Err(format!("test anchor `{Test_Path}` has no Cargo package manifest"))
}

fn Rust_Location(
	Root: &Path,

	Test_Path: &str,
) -> Result<(String, String, String), String> {
	let Package = Package_Dir_Of(Root, Test_Path)?;

	let (Package_Name, Tests) = Read_Manifest(Root, &Package)?;

	let Prefix = format!("{Package}/");

	let Relative = Test_Path
		.strip_prefix(Prefix.as_str())
		.unwrap_or(Test_Path)
		.to_string();

	if let Some(Target) = Tests.get(&Relative) {
		return Ok((Package, Package_Name, Target.clone()));
	}

	if Test_Path.starts_with(&Prefix) {
		return Ok((Package, Package_Name, String::new()));
	}

	Err(format!(
		"test anchor `{Test_Path}` is outside its Cargo package `{Package}`"
	))
}

/// The nearest ancestor `tsconfig.json` of one script file or project
/// directory, Land-root relative; `None` when no ancestor carries one.
fn Tsconfig_Path(Root: &Path, Path: &str) -> Option<String> {
	let mut Current = Path.trim_end_matches('/').to_string();

	let Full = Root.join(&Current);

	if Full.is_file() || !Full.is_dir() {
		Current = match Current.rfind('/') {
			Some(At) => Current[..At].to_string(),

			None => String::new(),
		};
	}

	loop {
		let Candidate = match Current.is_empty() {
			true => String::from("tsconfig.json"),

			false => format!("{Current}/tsconfig.json"),
		};

		if Root.join(&Candidate).is_file() {
			return Some(Candidate);
		}

		if Current.is_empty() {
			return None;
		}

		Current = match Current.rfind('/') {
			Some(At) => Current[..At].to_string(),

			None => String::new(),
		};
	}
}

/// Build the semantic cache identity of one suite.
///
/// # Errors
///
/// Returns `Err` when the suite's test, owner or TypeScript project row cannot
/// be fingerprinted (a symbolic or missing declaration), so the caller runs the
/// suite uncached.
pub fn Identity(
	Root: &Path,

	Suite: &Suite,

	Check: bool,
) -> Result<Hosted::Stage::Cache::Identity, String> {
	let Test_Row =
		Incremental::Content_Digest(Root, "test suite input", &Suite.Path)?;

	let Owner_Row =
		Incremental::Content_Digest(Root, "test suite owner", &Suite.Package)?;

	let Bytes = Test_Row.Bytes.to_string();

	let mut Input_Parts: Vec<String> = vec![
		String::from("land.test-impact-input/1"),
		Schema.to_string(),
		Suite.Kind.Label().to_string(),
		Suite.Path.clone(),
		Test_Row.Kind.clone(),
		Test_Row.SHA256.clone(),
		Bytes,
	];

	if Suite.Kind == Kind::TypeScript {
		match Tsconfig_Path(Root, &Suite.Path) {
			Some(Config_Path) => {
				let Row = Incremental::Content_Digest(
					Root,
					"TypeScript project",
					&Config_Path,
				)?;

				Input_Parts.push(String::from("tsconfig"));

				Input_Parts.push(Config_Path);

				Input_Parts.push(Row.Kind);

				Input_Parts.push(Row.SHA256);

				Input_Parts.push(Row.Bytes.to_string());
			},

			None => {
				Input_Parts.push(String::from("tsconfig"));

				Input_Parts.push(String::from("none"));
			},
		}
	}

	let Input_Refs: Vec<&str> =
		Input_Parts.iter().map(String::as_str).collect();

	let Input = Hosted::Stage::Digest_Parts(&Input_Refs);

	let Owner_Bytes = Owner_Row.Bytes.to_string();

	let Owner_Refs: [&str; 6] = [
		"land.test-impact-owner/1",
		Schema,
		Suite.Package.as_str(),
		Owner_Row.Kind.as_str(),
		Owner_Row.SHA256.as_str(),
		Owner_Bytes.as_str(),
	];

	let Owner = Hosted::Stage::Digest_Parts(&Owner_Refs);

	let mut Generator_Parts: Vec<String> = vec![
		String::from("land.test-impact-generator/1"),
		Schema.to_string(),
		Suite.Kind.Label().to_string(),
		Suite.Name.clone(),
		Suite.Path.clone(),
		Suite.Package.clone(),
		Suite.Target.clone(),
	];

	for Filter in &Suite.Filters {
		Generator_Parts.push(Filter.clone());
	}

	let Generator_Refs: Vec<&str> =
		Generator_Parts.iter().map(String::as_str).collect();

	let Generator = Hosted::Stage::Digest_Parts(&Generator_Refs);

	let Filters = Suite.Filters.join("\u{1f}");

	let Configuration = Incremental::Configuration_Digest(
		Stage,
		&Suite.Name,
		&[
			("kind", Suite.Kind.Label()),
			(
				"check",
				match Check {
					true => "true",

					false => "false",
				},
			),
			("filters", Filters.as_str()),
		],
	);

	Incremental::Identity_From_Digests(
		&Incremental::Namespace_Of(Stage),
		Stage,
		&Suite.Name,
		&Input,
		&Owner,
		&Generator,
		&Configuration,
	)
}

/// Whether the suite already has a verified pass outcome for its exact digests.
pub fn Cached(Root: &Path, Suite: &Suite, Check: bool) -> bool {
	match Identity(Root, Suite, Check) {
		Ok(Each) => {
			Incremental::Probe(Root, &Each, Stage, &Suite.Name).Is_Hit()
		},

		Err(_) => false,
	}
}

/// Record one passing outcome for the suite; a failed or uncacheable suite is
/// never recorded.
pub fn Record(Root: &Path, Suite: &Suite, Check: bool) -> bool {
	match Identity(Root, Suite, Check) {
		Ok(Each) => Incremental::Record(Root, &Each, Stage, &Suite.Name),

		Err(_) => false,
	}
}

/// Execute one selected suite through the shared `Test::Run` owners.
pub fn Execute(
	Root: &Path,

	Suite: &Suite,

	Check: bool,

	DryRun: bool,
) -> Result<(), String> {
	let Outcome = match Suite.Kind {
		Kind::Rust => {
			match Suite.Name.as_str() {
				"rust:full" => crate::Test::Run::Fn(Root, Check, DryRun),

				_ => {
					crate::Test::Run::Run_Rust(
						Root,
						&Suite.Package,
						&Suite.Package_Name,
						&Suite.Target,
						&Suite.Filters,
						Check,
						DryRun,
					)
				},
			}
		},

		Kind::Vitest => {
			crate::Test::Run::Run_Vitest(
				Root,
				&Suite.Package,
				&Suite.Path,
				&Suite.Filters,
				DryRun,
			)
		},

		Kind::TypeScript => {
			crate::Test::Run::Run_TypeCheck(
				Root,
				&Suite.Path,
				false,
				false,
				DryRun,
			)
		},
	};

	Outcome.map_err(|Why| Why.to_string())
}

/// Record one suite or shard-group execution as a `Hosted::Stage` telemetry
/// row so the existing `Performance::Metrics` owner aggregates test outcomes
/// with every other stage. `Stage` is `Maintain.Test` for one suite run and
/// `Maintain.Test.Shard` for one scheduled shard group; `Owner` is the
/// emitting test owner source path.
#[allow(clippy::too_many_arguments)]
pub fn Record_Telemetry(
	Stage_Name: &str,

	Owner: &str,

	Cache: Hosted::Stage::Cache_Status,

	Why: Hosted::Stage::Why_Rebuilt,

	Measured: Hosted::Stage::Measured,

	Success: bool,

	Changed: bool,

	Input_Digest: Option<&str>,

	Output_Digest: Option<&str>,
) {
	let mut Detail = Hosted::Stage::Detail::New(Cache, Why)
		.With_Success(Success)
		.With_Changed(Changed);

	if let Some(Digest) = Input_Digest {
		Detail = Detail.With_Input(Digest);
	}

	if let Some(Digest) = Output_Digest {
		Detail = Detail.With_Output(Digest);
	}

	::Generator::Stage::Record(Stage_Name, Owner, Measured, Detail);
}

/// Canonical pass-outcome digest of one suite outcome row.
pub fn Pass_Digest(Name: &str) -> String {
	Hosted::Stage::Cache::Digest_Outputs(&[Incremental::Pass_Output(
		Stage, Name,
	)])
}

/// Persist the unified performance metrics report for one selected test plan
/// and its run summary through the single `Performance::Metrics` owner
/// (`Emit::Verification::Fn`, which also records the shared verification ledger
/// outcomes at `Root`). An unchanged plan persists nothing because no test
/// suite is selected or executed.
pub fn Emit_Metrics(
	Root: &Path,

	Selection: Option<crate::Performance::Metrics::Selection::Counts::Struct>,

	Plan: &Plan,

	Summary: &Summary,

	Release: bool,

	Parallel_Lanes: Option<usize>,
) -> Result<(), String> {
	if Plan.Mode == Mode::Unchanged {
		return Ok(());
	}

	let Test =
		crate::Performance::Metrics::Selection::Test::Struct::From_Plan(Plan)
			.With_Summary(Summary)
			.With_Release(Release);

	crate::Performance::Metrics::Emit::Verification::Fn(
		Root,
		Selection,
		Some(Test),
		Parallel_Lanes,
	)?;

	Ok(())
}

/// Run every selected suite, reusing verified pass outcomes and never caching a
/// failure.
///
/// # Errors
///
/// Returns the runner error of the first failing suite; failed suites are never
/// recorded and always re-run.
pub fn Run(
	Root: &Path,

	Plan: &Plan,

	Check: bool,

	DryRun: bool,
) -> Result<Summary, String> {
	let _ = super::Cache::Maintain(Root, Plan, DryRun);

	Run_With(Root, Plan, Check, DryRun, |Suite| {
		Execute(Root, Suite, Check, DryRun)
	})
}

/// `Run` with the per-suite execution function injected for deterministic
/// tests.
///
/// # Errors
///
/// Returns the injected runner error of the first failing suite.
pub fn Run_With<F>(
	Root: &Path,

	Plan: &Plan,

	Check: bool,

	DryRun: bool,

	Run_Suite: F,
) -> Result<Summary, String>
where
	F: Fn(&Suite) -> Result<(), String>, {
	let mut Counts =
		Summary { Selected: Plan.Suites.len(), ..Summary::default() };

	match Plan.Mode {
		Mode::Unchanged => {
			println!("test-impact\tmode=unchanged\tsuites=0");

			return Ok(Counts);
		},

		_ => {},
	}

	println!(
		"test-impact\tmode={}\tsuites={}",
		Plan.Mode.Label(),
		Plan.Suites.len()
	);

	for Suite in &Plan.Suites {
		let Cacheable =
			Plan.Mode == Mode::Selected && !Suite.Negative_Controls && !DryRun;

		let ((Verdict, Resolved), Measured) = Hosted::Stage::Measure(|| {
			let mut Resolved: Option<Hosted::Stage::Cache::Identity> = None;

			if Cacheable {
				match Identity(Root, Suite, Check) {
					Ok(Each) => Resolved = Some(Each),

					Err(Why) => {
						println!("  uncached\t{}\t{Why}", Suite.Name);
					},
				}
			}

			let Verdict = Incremental::Run_Outcome(
				Root,
				Stage,
				&Suite.Name,
				Resolved.as_ref(),
				Cacheable,
				|| Run_Suite(Suite),
			);

			(Verdict, Resolved)
		});

		Record_Telemetry(
			"Maintain.Test",
			"Element/Maintain/Configuration/Source/Test/Impact.rs",
			Verdict.Cache,
			Verdict.Why,
			Measured,
			Verdict.Result.is_ok(),
			Verdict.Recorded,
			Verdict.Input_Digest.as_deref(),
			Verdict.Output_Digest.as_deref(),
		);

		if matches!(Verdict.Cache, Hosted::Stage::Cache_Status::Hit) {
			println!("  cached\t{}", Suite.Name);

			Counts.Cached += 1;

			continue;
		}

		match Verdict.Result {
			Ok(()) => {
				Counts.Passed += 1;

				if Resolved.is_some() && !Verdict.Recorded {
					println!("  record-failed\t{}", Suite.Name);
				}
			},

			Err(Why) => {
				Counts.Failed += 1;

				return Err(Why);
			},
		}
	}

	Ok(Counts)
}

#[cfg(test)]
mod Tests {
	use super::Full_Vitest_Packages;

	#[test]
	fn full_vitest_packages_streams_large_manifests_and_skips_unreadable() {
		let Root = std::env::temp_dir()
			.join(format!("land-test-impact-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		let Alpha = Root.join("Element/Alpha");

		let Beta = Root.join("Element/Beta");

		let Gamma = Root.join("Element/Gamma");

		std::fs::create_dir_all(&Alpha).expect("alpha dir");

		std::fs::create_dir_all(&Beta).expect("beta dir");

		std::fs::create_dir_all(&Gamma).expect("gamma dir");

		let Padding = "x".repeat(200_000);

		std::fs::write(
			Alpha.join("package.json"),
			format!(
				"{{\"scripts\":{{\"test\":\"vitest run\"}},\"pad\":\"{Padding}\"}}"
			),
		)
		.expect("alpha manifest");

		std::fs::write(
			Beta.join("package.json"),
			format!("{{\"pad\":\"{Padding}\"}}"),
		)
		.expect("beta manifest");

		std::fs::write(Gamma.join("package.json"), [0xFFu8, b'{'])
			.expect("gamma manifest");

		assert_eq!(
			vec![String::from("Element/Alpha")],
			Full_Vitest_Packages(&Root)
		);

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::{io::BufRead, path::Path};

use bbtree::unsync::BBTreeMap;

use crate::Validate::{Incremental, Select};
