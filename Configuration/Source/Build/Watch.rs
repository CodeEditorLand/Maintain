//! # Build::Watch: filesystem-change-driven incremental development loop
//!
//! ## Contract
//!
//! - `Skipped(Path) -> bool`: whether one root-relative path is an output or
//!   metadata path the loop never treats as an input: `.git/**`, the shared
//!   `Hosted::Watch::Ignore::Default` segments, `Target/Knowledge.redb`,
//!   `.config/land/generated/**`, `Element/**/Generated/**` and generated
//!   rustdoc under `Element/**/Documentation/Rust/**`.
//! - `Normalize(Root, Path) -> Option<String>`: root-relative slash-normalized
//!   path for one changed path; `None` when the path is outside `Root`, empty,
//!   contains a parent/root/prefix component, exceeds `Maximum_Path_Length` or
//!   is `Skipped`.
//! - `Batch`: one deterministic normalized, deduplicated, ascending changed
//!   path batch with `Offered` and `Dropped` counters. `From_Events` consumes
//!   `Hosted::Watch::Event`s and `From_Paths` normalizes explicit paths.
//! - `Map(Root, &Batch) -> Result<Plan, String>`: maps the changed files to
//!   affected work through the existing owners only:
//!   - `Validate::Impact::Query(Root, &Batch.Paths)` is the one impact graph
//!     query: its embedded `Validate::Select` plan (via
//!     `Select::Build_With_Changed`) supplies the affected owners, validators,
//!     gates, rows, unit/vitest anchors, scenarios, probes and knowledge shards
//!     (`Validate::Shard` over `Store::Shard`), and its closure supplies the
//!     affected fact families, generated artifacts, generation-ledger
//!     producers, stage ids and knowledge shards;
//!   - the impact stage ids resolve to `Build::Pipeline::Stage` nodes and are
//!     ordered through `Build::Pipeline::Order_Stages`; each stage carries its
//!     semantic `Checkpoint_Key()` (the shared stage identity, never a second
//!     cache); an unmapped changed file (`Full_Fallback`) selects every
//!     semantic stage through `Order_Stages(Stage::All())` and, like a
//!     `Validate::Select::Mode::Full` / `Full_Fallback` selection, sets
//!     `Plan::Bypasses_Cache()` so a full cycle never resumes a checkpoint;
//!   - `Test::Impact::Build` selects the affected Rust, vitest and TypeScript
//!     suites and negative controls from the same changed-file list;
//!   - an empty batch is unchanged: no stage, shard, validator, gate or suite.
//! - `Run(Root, &Plan, DryRun)` / `Run_With(Root, &Plan, DryRun, Stage_Run,
//!   Verification_Run, Test_Run)`: executes only the affected work:
//!   - writing stage work runs only for the planned stages, in DAG order,
//!     through `Build::Pipeline::Run_Stages_Deferred` with checkpoint/resume
//!     over the shared verification ledger, or
//!     `Build::Pipeline::Run_Stages_Full_Deferred` when
//!     `Plan::Bypasses_Cache()` (full fallback or full verification selection)
//!     so full/release cycles bypass every stage checkpoint and the cycle owns
//!     the single verification prune; either path holds the single-builder lock
//!     `Build::Transaction::Lock::Fn`; a busy lock refuses the cycle before any
//!     stage, check or suite runs;
//!   - verification runs the selected gate and validator checks through
//!     `Gate::Incremental::Run_With_Plan` on the shared `Hosted::Stage::Cache`
//!     outcome cache; a failed outcome stops before the selected tests;
//!     selected scenarios bypass their cache through the same
//!     `Plan::Bypasses_Cache()` predicate;
//!   - tests run the selected suites through `Test::Shard::Run` inside one
//!     `Test::Cache::Defer_Maintenance_Scope` (the cycle owns the single
//!     pre-run invalidation and post-run prune) and never narrow an
//!     unknown-affected change; the emitted test metrics carry the same
//!     `Plan::Bypasses_Cache()` release/bypass flag;
//!   - `DryRun` writes nothing and invokes no stage, check or test executor;
//!     the caller prints the plan with `Plan::Print`.
//!   - verification cache maintenance runs once per cached, changed, non-dry
//!     cycle: `Invalidate_Plan` invalidates cross-owner verification outcomes
//!     before stages and `Prune_Plan` runs one generic prune over the
//!     verification namespaces not owned by `Gate::Incremental` or
//!     `Validate::Prune_Ledger` (`Generic_Prune_Excluded_Namespaces`;
//!     Gate-owned and Validate-owned namespaces are pruned once inside their
//!     own passes); `Plan::Bypasses_Cache()` (Full/Release/`Full_Fallback`)
//!     skips verification invalidation and prune entirely (scan-cache
//!     invalidation still runs), `DryRun` writes nothing and an unchanged plan
//!     (no changed path) returns before any work, matching the deferred
//!     pipeline and scenario bypass semantics; each changed non-dry cycle
//!     clears the process-local verification and package prune snapshots before
//!     running so a failed or bypass cycle that skips maintenance reports no
//!     stale prune while a successful cached cycle repopulates them via
//!     `Prune_Plan`;
//!   - a non-dry, changed `Run` records the compact impact-graph rows best
//!     effort through `Validate::Impact::Persist(Root)` after the cycle, then
//!     attaches this cycle's prune and `Plan::Impact_Closure()` to the nested
//!     `Pipeline` report (`With_Verification_Prune`/`With_Impact`), records the
//!     same closure in `Report::Impact`, and re-emits that Pipeline row before
//!     the test/verification metrics so the stored `Pipeline::Row::Struct` and
//!     top-level `verification_prune`/`impact` describe this cycle; `Run_With`
//!     keeps its injected seam, dry runs and unchanged plans write nothing.
//! - `Report::To_JSON` / `Report::To_JSONL` / `Report::Print`: deterministic
//!   projections of one cycle (summary counters, nested `pipeline` report,
//!   selected verification outcomes, test summary, additive top-level `impact`
//!   closure from `Report::Impact` on changed non-dry cycles and additive
//!   `verification_prune` from the shared `Validate::Incremental::Prune_Report`
//!   when a cached non-dry cycle pruned; dry/unchanged cycles leave both
//!   null/absent while bypass cycles carry the impact closure but no prune).
//!   Additive `Shard_Provenance`/`Certificate_Outcomes` fields snapshot
//!   `Provenance::Shard::Report_JSON` and
//!   `Validate::Certificate::Outcomes_JSON` at the cycle root for non-dry,
//!   changed cycles (`None` -> JSON null on dry/unchanged/unavailable); JSON
//!   and the `kind=watch` JSONL summary carry `shard_provenance` and
//!   `certificate_outcomes`, and JSONL emits `kind=shard-provenance`,
//!   `kind=certificate-outcomes` and `kind=impact` lines when present.
//!   `Plan::To_JSON` keeps its existing flat impact fields and adds the nested
//!   `impact` closure object from `Plan::Impact_Closure()`.
//! - `Loop`: the debounced watch scope wrapping the shared
//!   `Hosted::Watch::Session` (over `Hosted::Debounce::Coalescer`); `Submit`
//!   forwards events, `Arm_After` exposes the timer arm, `Pump(Generation)`
//!   drains aged events into a `Batch`, maps the plan and runs it, `Flush`
//!   drains every pending event, and `Dispose` closes the scope. It owns no
//!   watcher loop, timer, debounce, cache, ledger, shard table or stage list.
//! - `MUST NOT` create a second watcher, debounce, cache, ledger, shard table
//!   or stage list; `Hosted::Watch`, `Hosted::Execution`/`::Runtime::Pool`,
//!   `Hosted::Stage::Cache`, `Hosted::FactScan` (through the Rest fact stage's
//!   per-file scan cache), `Build::Pipeline`, `Validate::Select`,
//!   `Validate::Shard`, `Gate::Incremental`, `Test::Impact`,
//!   `Regenerate::Checkpoint` and `Build::Transaction::Lock` are the owners.
//! - `MUST` run writing stages one at a time under the single-builder lock
//!   (single writer); independent read-only checks run through the existing
//!   bounded Maintain pool (`Runtime::Pool` over `Hosted::Execution`) inside
//!   their owners, never a second pool or thread spawn.
//!
//! ## Limits
//!
//! - Mapping is declaration-level (`Build::Pipeline` selectors,
//!   `Validate::Select` metadata, `Test::Impact` anchors); it never guesses
//!   from source text. Any unmapped changed file falls back to every stage and
//!   the complete verification matrix.
//! - The loop never sleeps, polls or spawns an OS watcher: the caller feeds
//!   events and arms `Hosted::Debounce::Timer` from `Arm_After`.
//! - A stage body cannot be interrupted once started; a failed stage, a failed
//!   verification outcome or a failed test is reported and stops later work.
//! - `DryRun` prints nothing itself; it executes no stage, check or test and
//!   leaves the plan to the caller (`Plan::Print`).
//! - `Test::Impact::Build` re-derives its own `Validate::Select` plan from the
//!   same changed-file list; both selections are read-only metadata reads.

/// Schema tag of the serialized watch plan.
pub const Schema: &str = "Land.WatchPlan/1";

/// Schema tag of the watch cycle report (`Report::To_JSON` / `To_JSONL`).
pub const Report_Schema: &str = "Land.WatchReport/1";

/// Maximum normalized root-relative path length admitted into a batch.
pub const Maximum_Path_Length: usize = 1024;

/// Default debounce delay of one watch scope in milliseconds.
pub const Default_Delay_Millis: u64 = 250;

/// Default bounded pending-path capacity of one watch scope.
pub const Default_Capacity: usize = 4096;

/// Whether `Path` is a generated or metadata output the loop never treats as
/// an input.
pub fn Skipped(Path: &str) -> bool {
	let Normalized = Hosted::Path::Slash::Fn(Path);

	let Trimmed = Normalized.trim_start_matches("./").trim_start_matches('/');

	if Trimmed.is_empty() {
		return true;
	}

	if Trimmed.split('/').any(|Each| Each == ".git") {
		return true;
	}

	if Hosted::Watch::Ignore::Default(std::path::Path::new(Trimmed)) {
		return true;
	}

	if Common::Profile::Layout::Build::StoreFile::Is_Selector(Trimmed) {
		return true;
	}

	if Trimmed
		.strip_prefix(Common::Profile::Layout::Build::GeneratedDirectory::Const)
		.is_some_and(|Rest| Rest.starts_with('/'))
	{
		return true;
	}

	if let Some(Rest) = Trimmed.strip_prefix("Element/") {
		if Rest.split('/').any(|Each| Each == "Generated") {
			return true;
		}

		if Rest.contains("Documentation/Rust/") {
			return true;
		}
	}

	false
}

/// Root-relative slash-normalized path of one changed path, or `None` when it
/// is outside `Root`, not a normal relative path, too long or skipped.
pub fn Normalize(Root: &Path, Path: &Path) -> Option<String> {
	let Raw = Hosted::Path::Slash::Fn(&Path.to_string_lossy());

	if Raw.is_empty() || Raw.len() > Maximum_Path_Length {
		return None;
	}

	let Root_Text = Hosted::Path::Slash::Fn(&Root.to_string_lossy());

	let Root_Trimmed = Root_Text.trim_end_matches('/');

	let Absolute = Path.is_absolute()
		|| Raw.starts_with('/')
		|| (Raw.len() > 1 && Raw.as_bytes().get(1) == Some(&b':'));

	let Relative = if Absolute {
		if Root_Trimmed.is_empty() {
			return None;
		}

		let Head = Raw.get(..Root_Trimmed.len())?;

		let Same = if cfg!(windows) {
			Head.eq_ignore_ascii_case(Root_Trimmed)
		} else {
			Head == Root_Trimmed
		};

		if !Same {
			return None;
		}

		let Rest = Raw.get(Root_Trimmed.len()..)?;

		if !Rest.starts_with('/') {
			return None;
		}

		Rest.to_string()
	} else {
		Raw
	};

	let mut Parts: Vec<&str> = Vec::new();

	for Part in Relative.split('/') {
		match Part {
			"" | "." => {},

			".." => return None,

			Other => {
				if Other.contains(':') || Other.contains('\0') {
					return None;
				}

				Parts.push(Other);
			},
		}
	}

	if Parts.is_empty() {
		return None;
	}

	let Joined = Parts.join("/");

	if Skipped(&Joined) {
		return None;
	}

	Some(Joined)
}

/// One deterministic, normalized batch of changed root-relative paths.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Batch {
	/// Ascending root-relative slash-normalized changed paths.
	pub Paths: Vec<String>,

	/// Number of input events or paths offered to the batch.
	pub Offered: usize,

	/// Number dropped because they were outside the root, skipped or invalid.
	pub Dropped: usize,
}

impl Batch {
	/// Whether the batch contains no changed path.
	pub fn Is_Empty(&self) -> bool { self.Paths.is_empty() }

	/// Normalize and deduplicate explicit changed paths.
	pub fn From_Paths(Root: &Path, Paths: &[String]) -> Self {
		let mut Set: BBTreeSet<String> = BBTreeSet::new();

		let mut Dropped = 0usize;

		for Path in Paths {
			match Normalize(Root, Path::new(Path)) {
				Some(Each) => {
					Set.insert(Each);
				},

				None => Dropped += 1,
			}
		}

		Batch {
			Paths: Set.into_iter().collect(),

			Offered: Paths.len(),

			Dropped,
		}
	}

	/// Normalize and deduplicate watch events.
	pub fn From_Events(Root: &Path, Events: &[Hosted::Watch::Event]) -> Self {
		let mut Set: BBTreeSet<String> = BBTreeSet::new();

		let mut Dropped = 0usize;

		for Event in Events {
			match Normalize(Root, &Event.Path) {
				Some(Each) => {
					Set.insert(Each);
				},

				None => Dropped += 1,
			}
		}

		Batch {
			Paths: Set.into_iter().collect(),

			Offered: Events.len(),

			Dropped,
		}
	}
}

/// One affected semantic stage with its checkpoint identity and reasons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stage_Work {
	/// The affected stage in `Build::Pipeline` DAG order.
	pub Stage: crate::Build::Pipeline::Stage,

	/// The semantic checkpoint key of the stage (`Stage::Checkpoint_Key`).
	pub Key: String,

	/// Deterministic reasons the stage is affected.
	pub Reasons: Vec<String>,
}

/// One deterministic change-driven incremental plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
	/// Normalized changed paths the plan is based on.
	pub Changed: Vec<String>,

	/// Dropped events or paths from the batch.
	pub Dropped: usize,

	/// Owners that contain changed files, in registry order.
	pub Owners: Vec<String>,

	/// Owner labels affected by the impact closure.
	pub Impact_Owners: Vec<String>,

	/// Fact families fed by the changed files or selected ledger rows.
	pub Fact_Families: Vec<String>,

	/// Generated artifacts of the impacted producers and families.
	pub Artifacts: Vec<String>,

	/// Generation-ledger rows selected or reached by the closure.
	pub Producers: Vec<String>,

	/// Changed files no metadata row maps.
	pub Unmapped: Vec<String>,

	/// Knowledge shards affected by the impact closure, in `Store::Shard`
	/// order.
	pub Shards: Vec<String>,

	/// Cross-owner invalidation edges.
	pub Cross_Owner: Vec<crate::Validate::Impact::Cross::Edge>,

	/// Cross-shard invalidation edges.
	pub Cross_Shard: Vec<crate::Validate::Impact::Cross::Edge>,

	/// Deterministic impact closure reasons.
	pub Impact_Reasons: Vec<String>,

	/// Affected regeneration stages in DAG order.
	pub Stages: Vec<Stage_Work>,

	/// The shared verification selection over owners, validators, gates,
	/// rows, anchors, scenarios, probes and knowledge shards.
	pub Verification: crate::Validate::Select::Plan,

	/// The shared test-impact selection over Rust, vitest and TypeScript
	/// suites and negative controls.
	pub Tests: crate::Test::Impact::Plan,

	/// Whether an unmapped changed file forced the complete fallback.
	pub Full_Fallback: bool,

	/// Plan notes.
	pub Notes: Vec<String>,
}

impl Plan {
	/// Whether no changed path was supplied and nothing is impacted.
	pub fn Is_Unchanged(&self) -> bool { self.Changed.is_empty() }

	/// The selected semantic checkpoint keys in DAG order.
	pub fn Stage_Keys(&self) -> Vec<String> {
		self.Stages.iter().map(|Each| Each.Key.clone()).collect()
	}

	/// The selected semantic stage ids in DAG order.
	pub fn Stage_IDs(&self) -> Vec<String> {
		self.Stages.iter().map(|Each| Each.Stage.ID().to_string()).collect()
	}

	/// The selected validator names in registry order.
	pub fn Validator_Names(&self) -> Vec<String> {
		self.Verification.Validator_Names()
	}

	/// The selected gate names in selection order.
	pub fn Gate_Names(&self) -> Vec<String> {
		self.Verification.Gates.iter().map(|Each| Each.Name.clone()).collect()
	}

	/// The selected built-in scenario ids in builtin order.
	pub fn Scenario_Names(&self) -> Vec<String> {
		self.Verification
			.Scenarios
			.iter()
			.map(|Each| Each.Name.clone())
			.collect()
	}

	/// The selected knowledge shard names in `Store::Shard::All` order.
	pub fn Shard_Names(&self) -> Vec<String> {
		self.Verification.Shards.iter().map(|Each| Each.Name.clone()).collect()
	}

	/// The impacted knowledge shard names from the impact closure, in
	/// `Store::Shard::All` order.
	pub fn Closure_Shard_Names(&self) -> Vec<String> { self.Shards.clone() }

	/// Whether this plan bypasses stage and scenario caches: an unmapped
	/// changed file (`Full_Fallback`) or a full verification selection
	/// (`Validate::Select::Mode::Full` / `Full_Fallback`, as used by
	/// `--Full` / `--Release`). One predicate shared by the stage runner
	/// (`Build::Pipeline::Run_Stages_Full_Deferred`), the scenario runner and
	/// the verification cache maintenance hooks
	/// (`Invalidate_Plan`/`Prune_Plan`).
	pub fn Bypasses_Cache(&self) -> bool {
		self.Full_Fallback
			|| matches!(
				self.Verification.Mode,
				crate::Validate::Select::Mode::Full
					| crate::Validate::Select::Mode::Full_Fallback
			)
	}

	/// The typed Impact closure this plan carries, for shared metrics and
	/// report projections.
	pub fn Impact_Closure(&self) -> crate::Validate::Impact::Closure {
		crate::Validate::Impact::Closure {
			Mode: self.Verification.Mode,

			Full_Fallback: self.Full_Fallback,

			Owners: self.Impact_Owners.clone(),

			Fact_Families: self.Fact_Families.clone(),

			Producers: self.Producers.clone(),

			Artifacts: self.Artifacts.clone(),

			Stages: self
				.Stages
				.iter()
				.map(|Each| Each.Stage.ID().to_string())
				.collect(),

			Shards: self.Shards.clone(),

			Cross_Owner: self.Cross_Owner.clone(),

			Cross_Shard: self.Cross_Shard.clone(),

			Reasons: self.Impact_Reasons.clone(),
		}
	}

	/// The serialized plan (`Land.WatchPlan/1`).
	pub fn To_JSON(&self) -> serde_json::Value {
		let Stages: Vec<serde_json::Value> = self
			.Stages
			.iter()
			.map(|Each| {
				serde_json::json!({
					"id": Each.Stage.ID(),
					"key": Each.Key,
					"label": Each.Stage.Label(),
					"order": Each.Stage.Order(),
					"reasons": Each.Reasons,
				})
			})
			.collect();

		let Cross_Owner: Vec<serde_json::Value> =
			self.Cross_Owner.iter().map(|Each| Each.To_JSON()).collect();

		let Cross_Shard: Vec<serde_json::Value> =
			self.Cross_Shard.iter().map(|Each| Each.To_JSON()).collect();

		serde_json::json!({
				"artifacts": self.Artifacts,
				"bypass_cache": self.Bypasses_Cache(),
				"changed": self.Changed,
				"closure_shards": self.Shards,
				"cross_owner": Cross_Owner,
				"cross_shard": Cross_Shard,
				"dropped": self.Dropped,
				"fact_families": self.Fact_Families,
				"full_fallback": self.Full_Fallback,
				"impact": self.Impact_Closure().To_JSON(),
				"impact_owners": self.Impact_Owners,
			"notes": self.Notes,
			"owners": self.Owners,
			"probes": self.Verification.Probes.iter().map(|Each| Each.Name.clone()).collect::<Vec<String>>(),
			"producers": self.Producers,
			"reasons": self.Impact_Reasons,
			"scenarios": self.Scenario_Names(),
			"schema": Schema,
			"shards": self.Shard_Names(),
			"stages": Stages,
			"tests": self.Tests.To_JSON(),
			"unmapped": self.Unmapped,
			"verification": self.Verification.To_JSON(),
		})
	}

	/// Print the plan as deterministic `WATCH` lines; `Quiet` prints only the
	/// summary line. Non-quiet output includes the impact closure reasons
	/// (`WATCH  reason <Reason>`) after the shard lines.
	pub fn Print(&self, Quiet: bool) {
		let Mode = match self.Is_Unchanged() {
			true => "unchanged",

			false => {
				match self.Full_Fallback {
					true => "full-fallback",

					false => "selected",
				}
			},
		};

		println!(
			"WATCH  mode={} changed={} dropped={} owners={} fact-families={} producers={} artifacts={} stages={} shards={} validators={} gates={} tests={}",
			Mode,
			self.Changed.len(),
			self.Dropped,
			self.Owners.len(),
			self.Fact_Families.len(),
			self.Producers.len(),
			self.Artifacts.len(),
			self.Stages.len(),
			self.Shards.len(),
			self.Verification.Validators.len(),
			self.Verification.Gates.len(),
			self.Tests.Suites.len()
		);

		if Quiet {
			return;
		}

		for Note in &self.Notes {
			println!("WATCH  note :: {Note}");
		}

		for Owner in &self.Owners {
			println!("WATCH  owner {Owner}");
		}

		for Owner in &self.Impact_Owners {
			println!("WATCH  impact-owner {Owner}");
		}

		for Edge in &self.Cross_Owner {
			println!(
				"WATCH  cross-owner {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			);
		}

		for Edge in &self.Cross_Shard {
			println!(
				"WATCH  cross-shard {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			);
		}

		for Family in &self.Fact_Families {
			println!("WATCH  fact-family {Family}");
		}

		for Producer in &self.Producers {
			println!("WATCH  producer {Producer}");
		}

		for Artifact in &self.Artifacts {
			println!("WATCH  artifact {Artifact}");
		}

		for Unmapped in &self.Unmapped {
			println!("WATCH  unmapped {Unmapped}");
		}

		for Each in &self.Stages {
			println!(
				"WATCH  stage {} [{}] :: {}",
				Each.Stage.ID(),
				Each.Key,
				Each.Reasons.join("; ")
			);
		}

		for Shard in &self.Shards {
			println!("WATCH  shard {Shard}");
		}

		for Reason in &self.Impact_Reasons {
			println!("WATCH  reason {Reason}");
		}

		for Each in &self.Verification.Validators {
			println!(
				"WATCH  validator {} :: {}",
				Each.Name,
				Each.Reasons.join("; ")
			);
		}

		for Each in &self.Verification.Gates {
			println!(
				"WATCH  gate {} :: {}",
				Each.Name,
				Each.Reasons.join("; ")
			);
		}

		for Each in &self.Tests.Suites {
			println!(
				"WATCH  test {} {} :: {}",
				Each.Kind.Label(),
				Each.Name,
				Each.Reasons.join("; ")
			);
		}
	}
}

/// Map one normalized changed-file batch to affected stages, shards and checks.
///
/// # Errors
///
/// Returns an error when the impact query, verification selection or
/// test-impact selection cannot be built.
pub fn Map(Root: &Path, Batch: &Batch) -> Result<Plan, String> {
	let Impact = crate::Validate::Impact::Query(Root, &Batch.Paths)?;

	let Verification = Impact.Plan.clone();

	let Test_Request = crate::Test::Impact::Request {
		Changed: false,

		Affected: Vec::new(),

		Changed_Files: Some(Batch.Paths.clone()),

		Owners: Vec::new(),

		Generators: Vec::new(),

		Shards: Vec::new(),

		Full: false,

		Release: false,
	};

	let Tests = crate::Test::Impact::Build(Root, &Test_Request)?;

	let Full_Fallback = Impact.Full_Fallback;

	let mut Notes: Vec<String> = Vec::new();

	let Stages: Vec<crate::Build::Pipeline::Stage> = if Batch.Is_Empty() {
		Vec::new()
	} else if Full_Fallback {
		Notes.push(String::from(
			"full fallback: every semantic stage is selected because an unmapped changed file was reported",
		));

		crate::Build::Pipeline::Order_Stages(
			crate::Build::Pipeline::Stage::All(),
		)?
	} else {
		let mut Selected: Vec<crate::Build::Pipeline::Stage> = Vec::new();

		for ID in &Impact.Stages {
			if let Some(Node) = crate::Build::Pipeline::Stage::From_ID(ID) {
				if !Selected.contains(&Node) {
					Selected.push(Node);
				}
			}
		}

		crate::Build::Pipeline::Order_Stages(&Selected)?
	};

	let Stage_Work:Vec<Stage_Work> = Stages
		.into_iter()
		.map(|Each| {
			let mut Reasons:Vec<String> = Vec::new();

			if Full_Fallback {
				Reasons.push(String::from(
					"full-matrix fallback: an unmapped changed file selects every stage",
				));
			}

			for Path in &Batch.Paths {
				for Selector in
					Each.Inputs().iter().chain(Each.Outputs().iter())

				{
					if crate::Ownership::Collect::Input_Matches(*Selector, Path)

					{
						Reasons.push(format!(
							"changed file {Path} matches stage {} selector {Selector}",

							Each.ID()
						));
					}
				}
			}

			if Reasons.is_empty() {
				Reasons.push(format!(
					"Validate::Impact::Query selected stage {} from the changed files or graph closure",

					Each.ID()
				));
			}

			for Reason in Impact.Stage_Reasons(Each.ID()) {
				if !Reasons.contains(&Reason) {
					Reasons.push(Reason);
				}
			}

			Stage_Work {
				Key:Each.Checkpoint_Key().to_string(),

				Stage:Each,

				Reasons,
			}
		})
		.collect();

	if Batch.Is_Empty() {
		Notes.push(String::from(
			"no changed source or input path: nothing is impacted",
		));
	}

	let Impact_Owners = Impact.Impact_Owners.clone();

	let Cross_Owner = Impact.Cross_Owner.clone();

	let Cross_Shard = Impact.Cross_Shard.clone();

	let Impact_Reasons = Impact.Reasons();

	Ok(Plan {
		Changed: Batch.Paths.clone(),

		Dropped: Batch.Dropped,

		Owners: Impact.Owners.clone(),

		Impact_Owners,

		Fact_Families: Impact.Fact_Families.clone(),

		Artifacts: Impact.Artifacts.clone(),

		Producers: Impact.Producers.clone(),

		Unmapped: Impact.Unmapped.clone(),

		Shards: Impact.Shards.clone(),

		Cross_Owner,

		Cross_Shard,

		Impact_Reasons,

		Stages: Stage_Work,

		Verification,

		Tests,

		Full_Fallback,

		Notes,
	})
}

/// Execution result of one change-driven watch cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
	/// Whether the cycle was a dry run.
	pub Dry_Run: bool,

	/// Number of affected stages selected by the plan.
	pub Stages: usize,

	/// The stage DAG outcome, absent when no stage ran or on a dry run.
	pub Pipeline: Option<crate::Build::Pipeline::Report>,

	/// Selected gate and validator outcome rows.
	pub Verification: Vec<crate::Gate::Outcome::GateOutcomeRow>,

	/// Selected test-suite summary.
	pub Tests: crate::Test::Impact::Summary,

	/// Whether every executed stage, selected check and selected suite passed.
	pub Passed: bool,

	/// Verification-cache prune outcome for this cycle, absent on dry/bypass
	/// runs.
	pub Verification_Prune: Option<crate::Test::Cache::Prune_Report>,

	/// Impact closure context for this cycle, when known: changed non-dry
	/// cycles carry the plan's closure from the one `Validate::Impact` owner;
	/// dry/unchanged/unavailable cycles leave it `None` (JSON null).
	pub Impact: Option<crate::Validate::Impact::Closure>,

	/// Additive `shard_provenance` report projection
	/// (`Provenance::Shard::Report_JSON`) snapshotted at the cycle root, when
	/// known; `None` projects as JSON null (dry/unchanged/unavailable).
	pub Shard_Provenance: Option<serde_json::Value>,

	/// Additive `certificate_outcomes` report projection
	/// (`Validate::Certificate::Outcomes_JSON`) snapshotted at the cycle root,
	/// when known; `None` projects as JSON null.
	pub Certificate_Outcomes: Option<serde_json::Value>,
}

impl Report {
	/// Machine-readable projection of one cycle (`Land.WatchReport/1`):
	/// schema tag, summary counters, nested pipeline report, selected
	/// verification outcomes, test summary, additive top-level `impact` when
	/// known, `verification_prune` when a cached non-dry cycle pruned and the
	/// carried `shard_provenance`/`certificate_outcomes` snapshots.
	pub fn To_JSON(&self) -> serde_json::Value {
		let Verification: Vec<serde_json::Value> = self
			.Verification
			.iter()
			.map(|Each| {
				serde_json::json!({
					"detail": Each.Detail,
					"name": Each.Name,
					"passed": Each.Passed,
				})
			})
			.collect();

		serde_json::json!({
			"certificate_outcomes": self.Certificate_Outcomes,
			"dry_run": self.Dry_Run,
			"impact": self.Impact.as_ref().map(|Each| Each.To_JSON()),
			"passed": self.Passed,
			"pipeline": self.Pipeline.as_ref().map(|Each| Each.To_JSON()),
			"schema": Report_Schema,
			"shard_provenance": self.Shard_Provenance,
			"stages": self.Stages,
			"tests": {
				"cached": self.Tests.Cached,
				"failed": self.Tests.Failed,
				"passed": self.Tests.Passed,
				"selected": self.Tests.Selected,
			},
			"verification": Verification,
			"verification_prune": self.Verification_Prune.as_ref().map(|Each| Each.To_JSON()),
		})
	}

	/// Canonical JSON lines for this report owner: one `kind=watch` summary
	/// line (with additive `impact`/`verification_prune`/`shard_provenance`/
	/// `certificate_outcomes` context), one `kind=shard-provenance` line and
	/// one `kind=certificate-outcomes` line when the snapshot is present, one
	/// `kind=impact` line when `Report::Impact` is present, then one
	/// `kind=watch-verification` line per selected outcome in report order.
	pub fn To_JSONL(&self) -> String {
		let mut Out = String::new();

		let Summary = serde_json::json!({
			"certificate_outcomes": self.Certificate_Outcomes,
			"dry_run": self.Dry_Run,
			"impact": self.Impact.as_ref().map(|Each| Each.To_JSON()),
			"passed": self.Passed,
			"pipeline": self.Pipeline.as_ref().map(|Each| Each.To_JSON()),
			"schema": Report_Schema,
			"shard_provenance": self.Shard_Provenance,
			"stages": self.Stages,
			"tests": {
				"cached": self.Tests.Cached,
				"failed": self.Tests.Failed,
				"passed": self.Tests.Passed,
				"selected": self.Tests.Selected,
			},
			"verification_prune": self.Verification_Prune.as_ref().map(|Each| Each.To_JSON()),
		});

		if let Some(Line) =
			crate::Performance::Metrics::Render::Line::Fn("watch", Summary)
		{
			Out.push_str(&Line);

			Out.push('\n');
		}

		if let Some(Shard) = &self.Shard_Provenance {
			if let Some(Line) = crate::Performance::Metrics::Render::Line::Fn(
				"shard-provenance",
				serde_json::json!({ "shard_provenance": Shard }),
			) {
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		if let Some(Certificate) = &self.Certificate_Outcomes {
			if let Some(Line) = crate::Performance::Metrics::Render::Line::Fn(
				"certificate-outcomes",
				serde_json::json!({ "certificate_outcomes": Certificate }),
			) {
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		if let Some(Impact) = &self.Impact {
			if let Some(Line) = crate::Performance::Metrics::Render::Line::Fn(
				"impact",
				serde_json::json!({ "impact": Impact.To_JSON() }),
			) {
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		for Each in &self.Verification {
			let Value = serde_json::json!({
				"detail": Each.Detail,
				"name": Each.Name,
				"passed": Each.Passed,
			});

			if let Some(Line) = crate::Performance::Metrics::Render::Line::Fn(
				"watch-verification",
				Value,
			) {
				Out.push_str(&Line);

				Out.push('\n');
			}
		}

		Out
	}

	/// Print the cycle report as deterministic `WATCH` lines; `Quiet` prints
	/// only the summary line.
	pub fn Print(&self, Quiet: bool) {
		println!(
			"WATCH  cycle passed={} dry-run={} stages={} verification={} tests={}/{} cached={} failed={}",
			self.Passed,
			self.Dry_Run,
			self.Stages,
			self.Verification.len(),
			self.Tests.Passed,
			self.Tests.Selected,
			self.Tests.Cached,
			self.Tests.Failed,
		);

		if Quiet {
			return;
		}

		if let Some(Pipeline) = &self.Pipeline {
			println!("WATCH  pipeline {}", Pipeline.Summary());
		}

		if let Some(Impact) = &self.Impact {
			println!(
				"WATCH  impact mode={} owners={} fact-families={} producers={} artifacts={} stages={} shards={} cross-owner={} cross-shard={}",
				Impact.Mode.Label(),
				Impact.Owners.len(),
				Impact.Fact_Families.len(),
				Impact.Producers.len(),
				Impact.Artifacts.len(),
				Impact.Stages.len(),
				Impact.Shards.len(),
				Impact.Cross_Owner.len(),
				Impact.Cross_Shard.len(),
			);
		}

		for Each in &self.Verification {
			println!(
				"WATCH  verification {} {} :: {}",
				match Each.Passed {
					true => "pass",
					false => "fail",
				},
				Each.Name,
				Each.Detail
			);
		}

		if let Some(Prune) = &self.Verification_Prune {
			println!("WATCH  verification-prune {}", Prune.Summary());
		}

		if let Some(Shard) = &self.Shard_Provenance {
			println!(
				"WATCH  shard-provenance roots={} shard_outcomes={} certificate_outcomes={} certificate_cache={}",
				Shard["shards"].as_array().map(Vec::len).unwrap_or(0),
				Shard["shard_outcomes"].as_array().map(Vec::len).unwrap_or(0),
				Shard["certificate_outcomes"]
					.as_array()
					.map(Vec::len)
					.unwrap_or(0),
				Shard["certificate_cache"].is_null() == false,
			);
		}

		if let Some(Certificate) = &self.Certificate_Outcomes {
			println!(
				"WATCH  certificate-outcomes rows={} collector={}",
				Certificate["outcomes"].as_array().map(Vec::len).unwrap_or(0),
				Certificate["collector"].is_null() == false,
			);
		}
	}
}

/// Run selected declarative scenarios through the cached scenario runner and
/// fold each verdict into one `Scenario:<ID>` gate outcome. Full/fallback plans
/// bypass the scenario cache so Release/Full semantics stay uncached.
pub fn Scenario_Outcomes(
	Root: &Path,

	Scenarios: &[String],

	Bypass_Cache: bool,
) -> Vec<crate::Gate::Outcome::GateOutcomeRow> {
	let Overrides = bbtree::unsync::BBTreeMap::new();

	Scenarios
		.iter()
		.map(|ID| {
			let Outcome = ::Scenario::Runner::Entry::Run_With_Mode::Fn(
				Root,
				ID,
				false,
				&Overrides,
				Bypass_Cache,
			);

			let Result = match Outcome {
				Ok(Each) => {
					match Each.Report.Verdict {
						::Scenario::Report::Verdict::Pass => Ok(()),

						::Scenario::Report::Verdict::Fail => {
							Err(format!(
								"scenario {ID} failed: {} failed, {} errored of {} steps",
								Each.Report.Summary.Failed,
								Each.Report.Summary.Errored,
								Each.Report.Summary.Total,
							))
						},
					}
				},

				Err(Why) => Err(Why),
			};

			crate::Gate::Outcome::GateOutcomeRow::New(
				&format!("Scenario:{ID}"),
				Result,
			)
		})
		.collect()
}

/// Pre-run cache maintenance for one watch cycle: invalidate the shared scan
/// cache, every cross-owner verification outcome and every cross-owner package
/// copy/stage cache entry for the changed paths (returns the number of
/// verification entries evicted; unrelated changes leave every cache entry
/// intact and non-package namespaces are never touched).
pub fn Invalidate_Changed(Root: &Path, Changed: &[String]) -> usize {
	let _ =
		crate::Validate::Impact::Cross::Invalidate_Scan_Cache(Root, Changed);

	let _ = crate::Build::Package::Cache::Invalidate_Cross_Owner(Root, Changed);

	crate::Test::Cache::Invalidate_Cross_Owner(Root, Changed)
}

/// Post-run verification cache prune for one watch cycle: the shared test
/// maintenance pass (removed test-suite, removed-manifest-scenario/certificate,
/// retired stage-checkpoint and retired shard rows included) in one collection
/// pass over every verification namespace not owned by Gate::Incremental or
/// Validate::Prune_Ledger (`Generic_Prune_Excluded_Namespaces`); Gate-owned and
/// Validate-owned namespaces are pruned once inside their own passes.
pub fn Prune_Verification_Cache(
	Root: &Path,
) -> crate::Test::Cache::Prune_Report {
	crate::Test::Cache::Prune_Maintenance_Except(
		Root,
		crate::Validate::Incremental::Generic_Prune_Excluded_Namespaces,
		crate::Test::Cache::Maximum_Entries,
	)
}

/// Pre-run cache maintenance for one watch cycle. Dry runs, unchanged plans and
/// cache-bypassing plans (Full/Release/`Full_Fallback`) skip verification and
/// package-cache invalidation so uncached cycles never mutate verification
/// outcomes or package cache entries; scan cache invalidation still runs for
/// cache-bypassing plans so later cached cycles see fresh scans.
pub fn Invalidate_Plan(Root: &Path, Plan: &Plan, DryRun: bool) -> usize {
	if DryRun || Plan.Is_Unchanged() {
		return 0;
	}

	if Plan.Bypasses_Cache() {
		let _ = crate::Validate::Impact::Cross::Invalidate_Scan_Cache(
			Root,
			&Plan.Changed,
		);

		return 0;
	}

	Invalidate_Changed(Root, &Plan.Changed)
}

/// Post-run verification cache maintenance for one watch cycle: one generic
/// prune of every verification namespace not owned by `Gate::Incremental` or
/// `Validate::Prune_Ledger` (`Generic_Prune_Excluded_Namespaces`) on cached,
/// changed, non-dry cycles; dry, unchanged and cache-bypassing plans
/// (Full/Release/`Full_Fallback`) skip it entirely.
pub fn Prune_Plan(
	Root: &Path,

	Plan: &Plan,

	DryRun: bool,
) -> Option<crate::Test::Cache::Prune_Report> {
	if DryRun || Plan.Is_Unchanged() || Plan.Bypasses_Cache() {
		return None;
	}

	Some(Prune_Verification_Cache(Root))
}

/// Execute one change-driven plan with the real owners.
///
/// # Errors
///
/// Returns an error when the single-builder lock is held by another live
/// build, when an affected stage fails, or when a selected test suite fails.
pub fn Run(Root: &Path, Plan: &Plan, DryRun: bool) -> Result<Report, String> {
	let Bypass = Plan.Bypasses_Cache();

	// Each changed non-dry cycle owns its prune snapshots: clear the previous
	// cycle's process-local snapshots so a failed cycle that skips maintenance
	// (or a bypass cycle) reports no stale prune, while a successful cached
	// cycle repopulates them through `Prune_Plan`. Pending invalidation counts
	// stay intact.
	if !DryRun && !Plan.Is_Unchanged() {
		crate::Validate::Incremental::Clear_Last_Prune();

		crate::Build::Package::Cache::Clear_Last_Prune();
	}

	let _ = Invalidate_Plan(Root, Plan, DryRun);

	let Outcome = Run_With(
		Root,
		Plan,
		DryRun,
		|Stages| {
			match Bypass {
				true => {
					crate::Build::Pipeline::Run_Stages_Full_Deferred(
						Root, Stages,
					)
					.map(Some)
				},

				false => {
					crate::Build::Pipeline::Run_Stages_Deferred(Root, Stages)
						.map(Some)
				},
			}
		},
		|Selection| {
			let mut Outcomes =
				crate::Gate::Incremental::Run_With_Plan(Root, Selection, true);

			let Scenario_IDs: Vec<String> = Selection
				.Scenarios
				.iter()
				.map(|Each| Each.Name.clone())
				.collect();

			Outcomes.extend(Scenario_Outcomes(Root, &Scenario_IDs, Bypass));

			Outcomes
		},
		|Tests| {
			let _Deferred =
				crate::Test::Cache::Defer_Maintenance_Scope::Enter();

			crate::Test::Shard::Run(Root, Tests, false, DryRun)
		},
	);

	let mut Outcome = Outcome;

	if !DryRun && !Plan.Is_Unchanged() {
		// Post-cycle maintenance and Pipeline context attachment run before the
		// metrics emit so the stored Pipeline_Row and top-level
		// Verification_Prune describe this cycle instead of the deferred stage
		// runner's empty context. Persist/prune still run only on a successful
		// cycle (matching the previous error path, which emits failed metrics
		// and then returns the error).
		if let Ok(Each) = &mut Outcome {
			let _ = crate::Validate::Impact::Persist(Root);

			Each.Verification_Prune = Prune_Plan(Root, Plan, DryRun);

			let Impact = Plan.Impact_Closure();

			Each.Impact = Some(Impact.clone());

			if let Some(Pipeline) = Each.Pipeline.take() {
				let mut Pipeline = Pipeline.With_Impact(Impact);

				if let Some(Prune) = &Each.Verification_Prune {
					Pipeline = Pipeline.With_Verification_Prune(Prune.clone());
				}

				Each.Pipeline = Some(Pipeline);
			}
		}

		let Report_Summary = match &Outcome {
			Ok(Each) => Each.Tests,

			Err(_) => {
				crate::Test::Impact::Summary {
					Selected: Plan.Tests.Suites.len(),

					Passed: 0,

					Cached: 0,

					Failed: 1,
				}
			},
		};

		// The deferred stage runner emitted a Pipeline row with no Impact/prune
		// context; re-emit the attached row before the test/verification
		// metrics so Emit::Support::Preserve_Pipeline carries it into the final
		// metrics report.
		if let Ok(Each) = &Outcome {
			if let Some(Pipeline) = &Each.Pipeline {
				let _ = crate::Performance::Metrics::Emit::Pipeline::Fn(
					Root, Pipeline,
				);
			}
		}

		let Selection =
			crate::Performance::Metrics::Selection::Counts::Struct::From_Plan(
				&Plan.Verification,
			)
			.With_Closure(&Plan.Impact_Closure());

		if let Err(Why) = crate::Test::Impact::Emit_Metrics(
			Root,
			Some(Selection),
			&Plan.Tests,
			&Report_Summary,
			Bypass,
			Some(crate::Test::Shard::Workers()),
		) {
			println!("  metrics\tunavailable\t{Why}");
		}
	}

	let Outcome = Outcome?;

	Ok(Outcome)
}

/// `Run` with the stage, verification and test executors injected.
///
/// # Errors
///
/// Returns the injected stage or test error, or the single-builder lock
/// refusal before any stage runs.
pub fn Run_With<Stage_Run, Verification_Run, Test_Run>(
	Root: &Path,

	Plan: &Plan,

	DryRun: bool,

	Stage_Run: Stage_Run,

	Verification_Run: Verification_Run,

	Test_Run: Test_Run,
) -> Result<Report, String>
where
	Stage_Run: FnOnce(
		&[crate::Build::Pipeline::Stage],
	)
		-> Result<Option<crate::Build::Pipeline::Report>, String>,
	Verification_Run: FnOnce(
		&crate::Validate::Select::Plan,
	) -> Vec<crate::Gate::Outcome::GateOutcomeRow>,
	Test_Run: FnOnce(
		&crate::Test::Impact::Plan,
	) -> Result<crate::Test::Impact::Summary, String>, {
	if DryRun {
		return Ok(Report {
			Dry_Run: true,

			Stages: Plan.Stages.len(),

			Pipeline: None,

			Verification: Vec::new(),

			Tests: crate::Test::Impact::Summary::default(),

			Passed: true,

			Verification_Prune: None,

			Impact: None,

			Shard_Provenance: None,

			Certificate_Outcomes: None,
		});
	}

	if Plan.Is_Unchanged() {
		return Ok(Report {
			Dry_Run: false,

			Stages: 0,

			Pipeline: None,

			Verification: Vec::new(),

			Tests: crate::Test::Impact::Summary::default(),

			Passed: true,

			Verification_Prune: None,

			Impact: None,

			Shard_Provenance: None,

			Certificate_Outcomes: None,
		});
	}

	let _Lock = if Plan.Stages.is_empty() {
		None
	} else {
		match crate::Build::Transaction::Lock::Fn(Root) {
			Ok(Guard) => Some(Guard),

			Err(Cause) => {
				return Err(format!(
					"watch: another build holds the single-builder lock: {Cause}"
				));
			},
		}
	};

	let Pipeline = if Plan.Stages.is_empty() {
		None
	} else {
		let Stages: Vec<crate::Build::Pipeline::Stage> =
			Plan.Stages.iter().map(|Each| Each.Stage).collect();

		Stage_Run(&Stages)?
	};

	let Verification = if Plan.Verification.Validators.is_empty()
		&& Plan.Verification.Gates.is_empty()
		&& Plan.Verification.Mode == crate::Validate::Select::Mode::Unchanged
	{
		Vec::new()
	} else {
		Verification_Run(&Plan.Verification)
	};

	let Verification_Passed = Verification.iter().all(|Each| Each.Passed);

	let Tests = if Verification_Passed {
		Test_Run(&Plan.Tests)?
	} else {
		crate::Test::Impact::Summary::default()
	};

	let Pipeline_Passed = match &Pipeline {
		Some(Each) => Each.Passed,

		None => true,
	};

	let Passed = Pipeline_Passed && Verification_Passed && Tests.Failed == 0;

	let (Shard_Provenance, Certificate_Outcomes) =
		if Root.as_os_str().is_empty() {
			(None, None)
		} else {
			(
				Some(crate::Provenance::Shard::Report_JSON(Root)),
				Some(crate::Validate::Certificate::Outcomes_JSON(Root)),
			)
		};

	Ok(Report {
		Dry_Run: false,

		Stages: Plan.Stages.len(),

		Pipeline,

		Verification,

		Tests,

		Passed,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance,

		Certificate_Outcomes,
	})
}

/// What one `Loop::Pump` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pump_Outcome {
	/// Nothing aged yet; re-arm from `Loop::Arm_After`.
	Pending,

	/// A stale timer generation was rejected.
	Stale,

	/// The watch scope was disposed.
	Closed,

	/// Aged events were normalized, mapped and run.
	Ready {
		/// The normalized changed-file batch.
		Batch: Batch,

		/// The mapped and executed plan result.
		Result: Result<Report, String>,
	},
}

/// One debounced watch scope wired to the change-driven incremental loop.
pub struct Loop {
	Root: PathBuf,

	Watch: Hosted::Watch::Session,

	DryRun: bool,
}

impl Loop {
	/// Opens a watch loop over the shared system clock.
	pub fn New(
		Root: &Path,

		Options: Hosted::Debounce::Options,

		DryRun: bool,
	) -> Self {
		Self {
			Root: Root.to_path_buf(),

			Watch: Hosted::Watch::Session::New(Options),

			DryRun,
		}
	}

	/// Opens a watch loop over an injected clock.
	pub fn With_Clock(
		Root: &Path,

		Options: Hosted::Debounce::Options,

		Clock: Arc<dyn Hosted::Time::Clock>,

		DryRun: bool,
	) -> Self {
		Self {
			Root: Root.to_path_buf(),

			Watch: Hosted::Watch::Session::With_Clock(Options, Clock),

			DryRun,
		}
	}

	/// Default debounce options (`250 ms`, `4096` pending paths).
	pub fn Default_Options() -> Hosted::Debounce::Options {
		Hosted::Debounce::Options::New(
			Duration::from_millis(Default_Delay_Millis),
			Default_Capacity,
		)
	}

	/// The watched Land root.
	pub fn Root(&self) -> &Path { &self.Root }

	/// Forward one watch event to the shared debounced session.
	pub fn Submit(
		&mut self,

		Event: Hosted::Watch::Event,
	) -> Hosted::Watch::Submit_Outcome {
		self.Watch.Submit(Event)
	}

	/// The earliest remaining delay and its generation, or `None`.
	pub fn Arm_After(&self) -> Option<Hosted::Debounce::Arm> {
		self.Watch.Arm_After()
	}

	/// The current timer generation.
	pub fn Generation(&self) -> u64 { self.Watch.Generation() }

	/// Number of pending paths.
	pub fn Pending(&self) -> usize { self.Watch.Pending() }

	/// Whether the watch scope has been disposed.
	pub fn Is_Closed(&self) -> bool { self.Watch.Is_Closed() }

	/// Permanently close the watch scope and discard pending events.
	pub fn Dispose(&mut self) -> Hosted::Debounce::Dispose_Outcome {
		self.Watch.Dispose()
	}

	/// Read-only view of the shared watch session.
	pub fn Watch(&self) -> &Hosted::Watch::Session { &self.Watch }

	/// Tick the shared session; when events age, normalize the batch, map the
	/// plan and run only the affected work.
	pub fn Pump(&mut self, Generation: u64) -> Pump_Outcome {
		match self.Watch.Tick(Generation) {
			Hosted::Watch::Tick_Outcome::Ready { Events } => {
				let Batch = Batch::From_Events(&self.Root, &Events);

				let Result = Map(&self.Root, &Batch)
					.and_then(|Plan| Run(&self.Root, &Plan, self.DryRun));

				Pump_Outcome::Ready { Batch, Result }
			},

			Hosted::Watch::Tick_Outcome::Pending => Pump_Outcome::Pending,

			Hosted::Watch::Tick_Outcome::Stale => Pump_Outcome::Stale,

			Hosted::Watch::Tick_Outcome::Closed => Pump_Outcome::Closed,
		}
	}

	/// Drain every pending event in ascending path order, map and run.
	pub fn Flush(&mut self) -> Result<Report, String> {
		let Events = self.Watch.Flush();

		let Batch = Batch::From_Events(&self.Root, &Events);

		let Plan = Map(&self.Root, &Batch)?;

		Run(&self.Root, &Plan, self.DryRun)
	}
}

#[cfg(test)]
mod Tests;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
