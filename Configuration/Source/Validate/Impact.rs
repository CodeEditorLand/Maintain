//! # Validate::Impact: the incremental impact graph owner
//!
//! ## Contract
//!
//! - One impact graph maps changed upstream/source files -> fact families ->
//!   generated artifacts -> owning generators/derivations -> validators, gates,
//!   matrix rows and tests. The typed edge rows live in `Graph`; the Rest fact
//!   family inputs live in `Rest::Fact::Family`; the selection owner stays
//!   `Validate::Select`; the shard taxonomy stays `Store::Shard` through
//!   `Validate::Shard`; the stage DAG stays `Build::Pipeline`; persistence is
//!   `Hosted::Stage::Cache` through `Persist`.
//! - `Build(<Root>) -> Result<Graph, String>`: pure metadata graph build; no
//!   filesystem read or write and no cache mutation.
//! - `Query(<Root>, <Changed>) -> Result<Query, String>`: pure changed-file
//!   impact. Selection columns (`Mode`, `Changed`, `Unmapped`, `Full_Fallback`,
//!   `Owners`, `Rows`, `Validators`, `Gates`, `Unit_Tests`, `Vitest_Tests`,
//!   `Scenarios`, `Probes` and the embedded `Plan`) are the exact
//!   `Validate::Select::Build_With_Changed` result for the same changed files;
//!   `Fact_Families`, `Producers`, `Artifacts`, `Stages` and `Shards` are the
//!   graph closure over those files and selected ledger rows.
//! - `Query_Request(<Root>, <Request>)`: the same query for an explicit
//!   `Validate::Select::Request` (`Changed`, `Affected`, `Owners`,
//!   `Generators`, `Shards`); `Plan` is `Validate::Select::Build` unchanged.
//! - `Load(<Root>)`: incremental graph load through the shared stage cache; a
//!   verified hit decodes the persisted typed rows, a miss rebuilds and records
//!   best effort. `Persist(<Root>)` writes the compact rows.
//! - `Shards::Of_File/Of_Owner/Of_Generator/Of_Section`: shard impact queries
//!   over the same graph and `Store::Shard`.
//! - `Closure` / `Query::Closure_JSON` / `Closure_JSON(Root, Request)` /
//!   `Closure_From_Plan(Root, Plan)`: the compact typed closure
//!   (`Land.ImpactClosure/1`: owners, fact families, producers, artifacts,
//!   stages, shards, cross-owner/cross-shard invalidation edges and
//!   deterministic reasons) for Gate, Validate, Test and Watch reports.
//!   `Query_Plan(Root, Plan)` builds the same query from an already-built
//!   `Validate::Select` plan.
//! - `Cross`: cross-owner and cross-shard invalidation edges derived from the
//!   graph; a changed shard or owner transitively invalidates its dependent
//!   shards/owners through producer input/output sections, fact families and
//!   artifact consumers, and the triggered edges are reported
//!   deterministically.
//! - Closure walks keep visited sets and terminate on cyclic metadata; renamed
//!   paths are both sides of the change set (`Select::Parse_Porcelain`), and
//!   the graph maps each side independently.
//! - `MUST NOT` create a parallel selector, registry, cache, store kind or JSON
//!   artifact; `MUST NOT` execute a check, gate, test or build.
//!
//! ## Limits
//!
//! - `Query` is read-only and never writes the stage cache; call `Load` or
//!   `Persist` to persist the compact graph rows.
//! - `Producers` is the union of the selected `Plan.Generators` rows and the
//!   fact-family/artifact graph closure; `Artifacts` are those producers'
//!   declared outputs plus the impacted families' generated outputs, sorted.
//! - `Stages` are `Build::Pipeline::Stage::ID()` kebab identifiers in DAG
//!   declaration order, selected by `Build::Pipeline::Affected` plus the graph
//!   closure; validation and test execution remain with `Validate`/`Test`.

/// Schema tag of the serialized impact query.
pub const Schema: &str = "Land.ImpactQuery/1";

/// The typed graph rows and metadata builder.
pub mod Graph;

/// Cross-owner and cross-shard invalidation edges over the graph.
pub mod Cross;

/// The compact persisted graph rows in the shared stage cache.
pub mod Persist;

/// The knowledge-shard impact queries.
pub mod Shards;

/// One deterministic impact query result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
	/// How the selection plan was produced.
	pub Mode: crate::Validate::Select::Mode,

	/// Sorted changed files the query is based on.
	pub Changed: Vec<String>,

	/// Changed files no metadata row maps; non-empty only in fallback mode.
	pub Unmapped: Vec<String>,

	/// Whether the selection owner fell back to the full matrix.
	pub Full_Fallback: bool,

	/// Owners that contain changed files, in registry order.
	pub Owners: Vec<String>,

	/// Owner labels affected by the closure (changed-file owners, impacted
	/// producer owners and the Rest fact owner when fact families are fed).
	pub Impact_Owners: Vec<String>,

	/// Cross-owner invalidation edges among the impacted owners.
	pub Cross_Owner: Vec<Cross::Edge>,

	/// Cross-shard invalidation edges among the impacted shards.
	pub Cross_Shard: Vec<Cross::Edge>,

	/// Fact families fed by the changed files or selected ledger rows, in
	/// `Rest::Fact::Family::Families` order.
	pub Fact_Families: Vec<String>,

	/// Generated artifacts of the impacted producers and families, sorted.
	pub Artifacts: Vec<String>,

	/// Generation-ledger rows selected by `Plan` or reached by the fact-family
	/// and artifact closure, in ledger order.
	pub Producers: Vec<String>,

	/// `Build::Pipeline::Stage::ID()` stages affected, in DAG order.
	pub Stages: Vec<String>,

	/// Selected validators, in registry order (exact `Select` selection).
	pub Validators: Vec<String>,

	/// Selected named gates, in declaration order (exact `Select` selection).
	pub Gates: Vec<String>,

	/// Selected verification-matrix rows, in matrix order.
	pub Rows: Vec<String>,

	/// Selected Rust test anchors, in matrix order.
	pub Unit_Tests: Vec<String>,

	/// Selected vitest anchors, in matrix order.
	pub Vitest_Tests: Vec<String>,

	/// Selected built-in scenarios, in builtin order.
	pub Scenarios: Vec<String>,

	/// Selected packaged probes, in matrix order.
	pub Probes: Vec<String>,

	/// Knowledge shards affected, in `Store::Shard::All` order.
	pub Shards: Vec<String>,

	/// The exact `Validate::Select` plan the selection columns come from.
	pub Plan: crate::Validate::Select::Plan,
}

/// The compact impact closure exposed in Gate, Validate, Test and Watch
/// reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closure {
	/// How the underlying selection plan was produced.
	pub Mode: crate::Validate::Select::Mode,

	/// Whether the selection owner fell back to the full matrix.
	pub Full_Fallback: bool,

	/// Owner labels affected by the closure.
	pub Owners: Vec<String>,

	/// Fact families fed by changed inputs or selected ledger rows.
	pub Fact_Families: Vec<String>,

	/// Generation-ledger rows selected or reached by the closure.
	pub Producers: Vec<String>,

	/// Generated artifacts of the impacted producers and families.
	pub Artifacts: Vec<String>,

	/// Affected stage ids in `Build::Pipeline` DAG order.
	pub Stages: Vec<String>,

	/// Affected knowledge shards in `Store::Shard::All` order.
	pub Shards: Vec<String>,

	/// Cross-owner invalidation edges.
	pub Cross_Owner: Vec<Cross::Edge>,

	/// Cross-shard invalidation edges.
	pub Cross_Shard: Vec<Cross::Edge>,

	/// Deterministic closure reasons.
	pub Reasons: Vec<String>,
}

impl Default for Closure {
	fn default() -> Self {
		Closure {
			Mode: crate::Validate::Select::Mode::Full,

			Full_Fallback: false,

			Owners: Vec::new(),

			Fact_Families: Vec::new(),

			Producers: Vec::new(),

			Artifacts: Vec::new(),

			Stages: Vec::new(),

			Shards: Vec::new(),

			Cross_Owner: Vec::new(),

			Cross_Shard: Vec::new(),

			Reasons: Vec::new(),
		}
	}
}

impl Closure {
	/// An empty closure for a full, release or unchanged plan with no changed
	/// inputs.
	pub fn Empty(Mode: crate::Validate::Select::Mode) -> Self {
		Closure { Mode, ..Closure::default() }
	}

	/// The canonical JSON object (`Land.ImpactClosure/1`).
	pub fn To_JSON(&self) -> serde_json::Value {
		serde_json::json!({
			"artifacts": self.Artifacts,
			"cross_owner": self.Cross_Owner.iter().map(Cross::Edge::To_JSON).collect::<Vec<_>>(),
			"cross_shard": self.Cross_Shard.iter().map(Cross::Edge::To_JSON).collect::<Vec<_>>(),
			"fact_families": self.Fact_Families,
			"full_fallback": self.Full_Fallback,
			"mode": self.Mode.Label(),
			"owners": self.Owners,
			"producers": self.Producers,
			"reasons": self.Reasons,
			"schema": Cross::Closure_Schema,
			"shards": self.Shards,
			"stages": self.Stages,
		})
	}

	/// The deterministic `IMPACT` text lines for `--Plan` output; `Quiet`
	/// returns only the summary line.
	pub fn Lines(&self, Quiet: bool) -> Vec<String> {
		let mut Out: Vec<String> = vec![format!(
			"IMPACT  mode={} full-fallback={} owners={} fact-families={} producers={} artifacts={} stages={} shards={} cross-owner={} cross-shard={} reasons={}",
			self.Mode.Label(),
			self.Full_Fallback,
			self.Owners.len(),
			self.Fact_Families.len(),
			self.Producers.len(),
			self.Artifacts.len(),
			self.Stages.len(),
			self.Shards.len(),
			self.Cross_Owner.len(),
			self.Cross_Shard.len(),
			self.Reasons.len()
		)];

		if Quiet {
			return Out;
		}

		for Owner in &self.Owners {
			Out.push(format!("IMPACT  owner {Owner}"));
		}

		for Family in &self.Fact_Families {
			Out.push(format!("IMPACT  fact-family {Family}"));
		}

		for Producer in &self.Producers {
			Out.push(format!("IMPACT  producer {Producer}"));
		}

		for Artifact in &self.Artifacts {
			Out.push(format!("IMPACT  artifact {Artifact}"));
		}

		for Stage in &self.Stages {
			Out.push(format!("IMPACT  stage {Stage}"));
		}

		for Shard in &self.Shards {
			Out.push(format!("IMPACT  shard {Shard}"));
		}

		for Edge in &self.Cross_Owner {
			Out.push(format!(
				"IMPACT  cross-owner {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			));
		}

		for Edge in &self.Cross_Shard {
			Out.push(format!(
				"IMPACT  cross-shard {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			));
		}

		for Reason in &self.Reasons {
			Out.push(format!("IMPACT  reason {Reason}"));
		}

		Out
	}

	/// Print the closure as deterministic `IMPACT` lines for `--Plan` text;
	/// `Quiet` prints only the summary line.
	pub fn Print(&self, Quiet: bool) {
		for Line in self.Lines(Quiet) {
			println!("{Line}");
		}
	}
}

impl Query {
	/// The serialized query (`Land.ImpactQuery/1`).
	pub fn To_JSON(&self) -> serde_json::Value {
		serde_json::json!({
			"artifacts": self.Artifacts,
			"changed": self.Changed,
			"cross_owner": self.Cross_Owner.iter().map(Cross::Edge::To_JSON).collect::<Vec<_>>(),
			"cross_shard": self.Cross_Shard.iter().map(Cross::Edge::To_JSON).collect::<Vec<_>>(),
			"fact_families": self.Fact_Families,
			"full_fallback": self.Full_Fallback,
			"gates": self.Gates,
			"impact_owners": self.Impact_Owners,
			"mode": self.Mode.Label(),
			"owners": self.Owners,
			"probes": self.Probes,
			"producers": self.Producers,
			"rows": self.Rows,
			"scenarios": self.Scenarios,
			"schema": Schema,
			"shards": self.Shards,
			"stages": self.Stages,
			"unit_tests": self.Unit_Tests,
			"unmapped": self.Unmapped,
			"validators": self.Validators,
			"vitest_tests": self.Vitest_Tests,
		})
	}

	/// Print one deterministic `IMPACT` summary and, when not `Quiet`, the
	/// non-empty impact lists.
	pub fn Print(&self, Quiet: bool) {
		println!(
			"IMPACT  mode={} changed={} unmapped={} fact-families={} producers={} artifacts={} stages={} validators={} gates={} rows={} unit-tests={} vitest-tests={} scenarios={} probes={} shards={}",
			self.Mode.Label(),
			self.Changed.len(),
			self.Unmapped.len(),
			self.Fact_Families.len(),
			self.Producers.len(),
			self.Artifacts.len(),
			self.Stages.len(),
			self.Validators.len(),
			self.Gates.len(),
			self.Rows.len(),
			self.Unit_Tests.len(),
			self.Vitest_Tests.len(),
			self.Scenarios.len(),
			self.Probes.len(),
			self.Shards.len()
		);

		if Quiet {
			return;
		}

		for (Label, Values) in [
			("fact-family", &self.Fact_Families),
			("producer", &self.Producers),
			("artifact", &self.Artifacts),
			("stage", &self.Stages),
			("validator", &self.Validators),
			("gate", &self.Gates),
			("row", &self.Rows),
			("unit-test", &self.Unit_Tests),
			("vitest-test", &self.Vitest_Tests),
			("scenario", &self.Scenarios),
			("probe", &self.Probes),
			("shard", &self.Shards),
		] {
			for Each in Values {
				println!("IMPACT  {Label} {Each}");
			}
		}

		for Edge in &self.Cross_Owner {
			println!(
				"IMPACT  cross-owner {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			);
		}

		for Edge in &self.Cross_Shard {
			println!(
				"IMPACT  cross-shard {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			);
		}
	}

	/// The compact typed closure of this query.
	pub fn Closure(&self) -> Closure {
		Closure {
			Mode: self.Mode,

			Full_Fallback: self.Full_Fallback,

			Owners: self.Impact_Owners.clone(),

			Fact_Families: self.Fact_Families.clone(),

			Producers: self.Producers.clone(),

			Artifacts: self.Artifacts.clone(),

			Stages: self.Stages.clone(),

			Shards: self.Shards.clone(),

			Cross_Owner: self.Cross_Owner.clone(),

			Cross_Shard: self.Cross_Shard.clone(),

			Reasons: self.Reasons(),
		}
	}

	/// The canonical closure JSON (`Land.ImpactClosure/1`).
	pub fn Closure_JSON(&self) -> serde_json::Value { self.Closure().To_JSON() }

	/// Deterministic closure reasons for reports: every fact family, producer,
	/// artifact, stage, shard and cross-owner/cross-shard invalidation edge.
	pub fn Reasons(&self) -> Vec<String> {
		let mut Out: Vec<String> = Vec::new();

		for Family in &self.Fact_Families {
			Out.push(format!(
				"impact closure: fact family {Family} is fed by changed inputs or selected ledger rows"
			));
		}

		for Producer in &self.Producers {
			Out.push(format!(
				"impact closure: producer {Producer} is selected or reached by the fact-family/artifact closure"
			));
		}

		for Artifact in &self.Artifacts {
			Out.push(format!(
				"impact closure: artifact {Artifact} is produced by an impacted producer or fact family"
			));
		}

		for Stage in &self.Stages {
			Out.push(format!(
				"impact closure: stage {Stage} is affected through Build::Pipeline selectors or graph closure"
			));
		}

		for Shard in &self.Shards {
			Out.push(format!("impact closure: shard {Shard} is impacted"));
		}

		for Edge in &self.Cross_Owner {
			Out.push(format!(
				"impact closure: cross-owner invalidation {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			));
		}

		for Edge in &self.Cross_Shard {
			Out.push(format!(
				"impact closure: cross-shard invalidation {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			));
		}

		Out
	}

	/// Deterministic closure reasons for one selected pipeline stage.
	pub fn Stage_Reasons(&self, Stage_ID: &str) -> Vec<String> {
		let mut Out: Vec<String> = Vec::new();

		if Stage_ID == Stage::RestInspectFact.ID() {
			for Family in &self.Fact_Families {
				Out.push(format!(
					"impact closure: fact family {Family} is fed by changed inputs or selected ledger rows"
				));
			}
		}

		if Stage_ID == Stage::Gate.ID()
			&& (!self.Validators.is_empty()
				|| !self.Gates.is_empty()
				|| !self.Rows.is_empty())
		{
			Out.push(format!(
				"impact closure: {} selected validators, {} selected gates, {} matrix rows",
				self.Validators.len(),
				self.Gates.len(),
				self.Rows.len()
			));
		}

		let Entries = Graph::Entries();

		for ID in &self.Producers {
			if let Some(Entry) =
				Entries.iter().find(|Each| Each.ID == ID.as_str())
			{
				if Entry_Stages(Entry).iter().any(|Each| Each.ID() == Stage_ID)
				{
					Out.push(format!(
						"impact closure: producer {ID} maps to stage {Stage_ID}"
					));
				}
			}
		}

		for Edge in &self.Cross_Shard {
			Out.push(format!(
				"impact closure: cross-shard invalidation {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			));
		}

		for Edge in &self.Cross_Owner {
			Out.push(format!(
				"impact closure: cross-owner invalidation {} -> {} via {}",
				Edge.From, Edge.To, Edge.Via
			));
		}

		Out
	}
}

/// Build the pure metadata impact graph; `Root` is accepted for a uniform
/// owner signature and no file is read or written.
///
/// # Errors
///
/// Returns a message when a metadata owner cannot be read.
pub fn Build(Root: &std::path::Path) -> Result<Graph::Graph, String> {
	let _ = Root;

	Graph::Graph::Build()
}

/// Load the persisted compact graph rows through the shared stage cache;
/// rebuild and record best effort on a miss.
///
/// # Errors
///
/// Returns a message when the graph cannot be built on a miss.
pub fn Load(Root: &std::path::Path) -> Result<Graph::Graph, String> {
	Persist::Load(Root)
}

/// Persist the compact graph rows through the shared stage cache.
///
/// # Errors
///
/// Returns a message when the graph cannot be built.
pub fn Persist(Root: &std::path::Path) -> Result<Persist::Outcome, String> {
	Persist::Persist(Root)
}

/// Build the pure changed-file impact query; `Changed` are root-relative or
/// absolute paths and the selection columns equal `Validate::Select` for the
/// same affected paths.
///
/// # Errors
///
/// Returns a message when `Validate::Select` refuses the changed paths or the
/// metadata graph cannot be built.
pub fn Query(
	Root: &std::path::Path,

	Changed: &[String],
) -> Result<Query, String> {
	let mut Set: BBTreeSet<String> = BBTreeSet::new();

	for Each in Changed {
		let Normal = crate::Validate::Select::Relative_Input(Root, Each);

		if !Normal.is_empty() {
			Set.insert(Normal);
		}
	}

	let List: Vec<String> = Set.into_iter().collect();

	if List.is_empty() {
		return Ok(Unchanged_Query());
	}

	let Request = crate::Validate::Select::Request {
		Affected: List.clone(),

		..Default::default()
	};

	let Plan = crate::Validate::Select::Build_With_Changed(
		Root,
		&Request,
		Vec::new(),
	)?;

	Resolve(Root, &Plan, &List)
}

/// Build the pure impact query for one explicit `Validate::Select::Request`;
/// `Plan` is `Validate::Select::Build` unchanged.
///
/// # Errors
///
/// Returns a message when `Validate::Select` refuses the request or the
/// metadata graph cannot be built.
pub fn Query_Request(
	Root: &std::path::Path,

	Request: &crate::Validate::Select::Request,
) -> Result<Query, String> {
	let Plan = crate::Validate::Select::Build(Root, Request)?;

	let Changed = Plan.Changed.clone();

	Resolve(Root, &Plan, &Changed)
}

/// Build the pure impact query from an already-built `Validate::Select` plan;
/// the selection columns are the plan unchanged.
///
/// # Errors
///
/// Returns a message when the metadata graph cannot be built.
pub fn Query_Plan(
	Root: &std::path::Path,

	Plan: &crate::Validate::Select::Plan,
) -> Result<Query, String> {
	Resolve(Root, Plan, &Plan.Changed)
}

/// The compact impact closure JSON (`Land.ImpactClosure/1`) for one explicit
/// `Validate::Select::Request`, for Validate/Gate report extras.
///
/// # Errors
///
/// Returns a message when `Validate::Select` refuses the request or the
/// metadata graph cannot be built.
pub fn Closure_JSON(
	Root: &std::path::Path,

	Request: &crate::Validate::Select::Request,
) -> Result<serde_json::Value, String> {
	Ok(Query_Request(Root, Request)?.Closure_JSON())
}

/// The compact impact closure JSON (`Land.ImpactClosure/1`) for an
/// already-built `Validate::Select` plan.
///
/// # Errors
///
/// Returns a message when the metadata graph cannot be built.
pub fn Closure_From_Plan(
	Root: &std::path::Path,

	Plan: &crate::Validate::Select::Plan,
) -> Result<serde_json::Value, String> {
	Ok(Query_Plan(Root, Plan)?.Closure_JSON())
}

/// The `--Plan` JSON object: the exact `Validate::Select` plan
/// (`Land.ImpactSelection/1`) plus its Impact closure under `impact`
/// (`Land.ImpactClosure/1`). The selection keys are unchanged.
///
/// # Errors
///
/// Returns a message when the metadata graph cannot be built.
pub fn Plan_JSON(
	Root: &std::path::Path,

	Plan: &crate::Validate::Select::Plan,
) -> Result<serde_json::Value, String> {
	let Closure = Query_Plan(Root, Plan)?.Closure();

	let mut Value = Plan.To_JSON();

	if let Some(Object) = Value.as_object_mut() {
		Object.insert(String::from("impact"), Closure.To_JSON());
	}

	Ok(Value)
}

/// Print the Impact closure for one `Validate::Select` plan after its
/// `Select::Print` text in `--Plan` output; a closure build failure prints
/// one deterministic error line unless `Quiet`.
pub fn Print_Plan_Closure(
	Root: &std::path::Path,

	Plan: &crate::Validate::Select::Plan,

	Quiet: bool,
) {
	match Query_Plan(Root, Plan) {
		Ok(Query) => Query.Closure().Print(Quiet),

		Err(Why) => {
			if !Quiet {
				println!("IMPACT  error {Why}");
			}
		},
	}
}

fn Unchanged_Query() -> Query {
	let Plan = crate::Validate::Select::Plan {
		Mode: crate::Validate::Select::Mode::Unchanged,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Owners: Vec::new(),

		Rows: Vec::new(),

		Generators: Vec::new(),

		Validators: Vec::new(),

		Gates: Vec::new(),

		Unit_Tests: Vec::new(),

		Vitest_Tests: Vec::new(),

		Scenarios: Vec::new(),

		Probes: Vec::new(),

		Shards: Vec::new(),

		Notes: vec![String::from(
			"no changed files were found; no impact is selected",
		)],
	};

	Query {
		Mode: crate::Validate::Select::Mode::Unchanged,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Full_Fallback: false,

		Owners: Vec::new(),

		Impact_Owners: Vec::new(),

		Cross_Owner: Vec::new(),

		Cross_Shard: Vec::new(),

		Fact_Families: Vec::new(),

		Artifacts: Vec::new(),

		Producers: Vec::new(),

		Stages: Vec::new(),

		Validators: Vec::new(),

		Gates: Vec::new(),

		Rows: Vec::new(),

		Unit_Tests: Vec::new(),

		Vitest_Tests: Vec::new(),

		Scenarios: Vec::new(),

		Probes: Vec::new(),

		Shards: Vec::new(),

		Plan,
	}
}

fn Resolve(
	Root: &std::path::Path,

	Plan: &crate::Validate::Select::Plan,

	Changed: &[String],
) -> Result<Query, String> {
	let Graph = Graph::Graph::Build()?;

	let Entries = Graph::Entries();

	let Declarations = Graph::Declarations();

	let Families = Rest::Fact::Family::Families();

	let mut Family_Set: BBTreeSet<String> = BBTreeSet::new();

	for File in Changed {
		for Family in Rest::Fact::Family::Of(File) {
			Family_Set.insert(Family.Name.to_string());
		}
	}

	for Name in &Plan.Generators {
		let Some(Entry) = Entries.iter().find(|Each| {
			Each.ID == Name.Name.as_str() || Each.Alias == Name.Name.as_str()
		}) else {
			continue;
		};

		for Selector in Entry.Inputs.iter().chain(Entry.Outputs.iter()) {
			for Family in Rest::Fact::Family::Of(Selector) {
				Family_Set.insert(Family.Name.to_string());
			}

			for Family in Rest::Fact::Family::Of_Section(Selector) {
				Family_Set.insert(Family.Name.to_string());
			}
		}
	}

	for Declaration in &Declarations {
		let Selected = match Declaration.Is_Validator {
			true => {
				Plan.Validators.iter().any(|Each| Each.Name == Declaration.Name)
			},

			false => {
				Plan.Gates.iter().any(|Each| Each.Name == Declaration.Name)
			},
		};

		if !Selected {
			continue;
		}

		for Family in Rest::Fact::Family::Of(Declaration.Input.Value) {
			Family_Set.insert(Family.Name.to_string());
		}

		for Family in Rest::Fact::Family::Of_Section(Declaration.Input.Value) {
			Family_Set.insert(Family.Name.to_string());
		}
	}

	let mut Producer_Set: BBTreeSet<String> = BBTreeSet::new();

	for Name in &Plan.Generators {
		Producer_Set.insert(Name.Name.clone());
	}

	for Name in &Family_Set {
		for Producer in Graph.Targets(
			Graph::Node_Kind::Fact_Family,
			Name,
			Graph::Relation::Feeds,
			Graph::Node_Kind::Producer,
		) {
			Producer_Set.insert(Producer);
		}
	}

	for File in Changed {
		for Entry in &Entries {
			let Matched = Entry.Outputs.iter().any(|Output| {
				crate::Validate::Select::Output_Matches(Output, File)
					|| crate::Validate::Select::Selector_Matches(Output, File)
			});

			if Matched {
				Producer_Set.insert(Entry.ID.to_string());
			}
		}
	}

	let Seeds: Vec<String> = Producer_Set.iter().cloned().collect();

	for ID in Graph.Producer_Closure(&Seeds) {
		Producer_Set.insert(ID);
	}

	let Producers: Vec<String> = Entries
		.iter()
		.filter(|Each| Producer_Set.contains(Each.ID))
		.map(|Each| Each.ID.to_string())
		.collect();

	let Fact_Families: Vec<String> = Families
		.iter()
		.filter(|Each| Family_Set.contains(Each.Name))
		.map(|Each| Each.Name.to_string())
		.collect();

	let mut Artifact_Set: BBTreeSet<String> = BBTreeSet::new();

	for ID in &Producer_Set {
		for Artifact in Graph.Targets(
			Graph::Node_Kind::Producer,
			ID,
			Graph::Relation::Produces,
			Graph::Node_Kind::Artifact,
		) {
			Artifact_Set.insert(Artifact);
		}
	}

	for Family in Families.iter().filter(|Each| Family_Set.contains(Each.Name))
	{
		for Output in Family.Outputs {
			Artifact_Set.insert((*Output).to_string());
		}
	}

	let Artifacts: Vec<String> = Artifact_Set.into_iter().collect();

	let mut Stage_Set: BBTreeSet<String> = BBTreeSet::new();

	for Stage in crate::Build::Pipeline::Affected(Root, Changed)? {
		Stage_Set.insert(Stage.ID().to_string());
	}

	if !Fact_Families.is_empty() {
		Stage_Set.insert(Stage::RestInspectFact.ID().to_string());
	}

	for Entry in Entries.iter().filter(|Each| Producer_Set.contains(Each.ID)) {
		for Stage in Entry_Stages(Entry) {
			Stage_Set.insert(Stage.ID().to_string());
		}
	}

	if !Plan.Validators.is_empty() || !Plan.Gates.is_empty() {
		Stage_Set.insert(Stage::Gate.ID().to_string());
	}

	let Stages: Vec<String> = crate::Build::Pipeline::Stage::All()
		.iter()
		.map(|Each| Each.ID().to_string())
		.filter(|Each| Stage_Set.contains(Each))
		.collect();

	let mut Shard_Found: Vec<String> = Vec::new();

	for File in Changed {
		Shard_Found.extend(Shards::Of_File(File));
	}

	for ID in &Producer_Set {
		Shard_Found.extend(Shards::Of_Generator(ID));
	}

	for Each in &Plan.Shards {
		Shard_Found.push(Each.Name.clone());
	}

	for Family in Families.iter().filter(|Each| Family_Set.contains(Each.Name))
	{
		for Section in Family.Sections {
			Shard_Found.extend(crate::Validate::Shard::Of_Section(Section));
		}
	}

	let (Shard_List, Cross_Shard) =
		Cross::Shard_Invalidation_Of(&Graph, &Shard_Found);

	let mut Owner_Seeds: Vec<String> =
		Plan.Owners.iter().map(|Each| Each.Name.clone()).collect();

	Owner_Seeds.extend(Cross::Owner_Labels(&Entries, &Producers));

	if !Fact_Families.is_empty()
		&& !Owner_Seeds.iter().any(|Each| Each == "Rest")
	{
		Owner_Seeds.push(String::from("Rest"));
	}

	let (Impact_Owners, Cross_Owner) =
		Cross::Owner_Invalidation_Of(&Graph, &Owner_Seeds);

	Ok(Query {
		Mode: Plan.Mode,

		Changed: Plan.Changed.clone(),

		Unmapped: Plan.Unmapped.clone(),

		Full_Fallback: Plan.Mode
			== crate::Validate::Select::Mode::Full_Fallback,

		Owners: Plan.Owners.iter().map(|Each| Each.Name.clone()).collect(),

		Impact_Owners,

		Cross_Owner,

		Cross_Shard,

		Fact_Families,

		Artifacts,

		Producers,

		Stages,

		Validators: Names(&Plan.Validators),

		Gates: Names(&Plan.Gates),

		Rows: Names(&Plan.Rows),

		Unit_Tests: Names(&Plan.Unit_Tests),

		Vitest_Tests: Names(&Plan.Vitest_Tests),

		Scenarios: Names(&Plan.Scenarios),

		Probes: Names(&Plan.Probes),

		Shards: Shard_List,

		Plan: Plan.clone(),
	})
}

fn Names(List: &[crate::Validate::Select::Selected]) -> Vec<String> {
	List.iter().map(|Each| Each.Name.clone()).collect()
}

fn Entry_Stages(Entry: &Graph::Entry) -> Vec<Stage> {
	let ID = Entry.ID;

	if ID.starts_with("Rest.Fact") {
		return vec![Stage::RestInspectFact];
	}

	if ID.contains("Provenance") {
		return vec![Stage::Provenance];
	}

	if ID.contains("Implementation") {
		return vec![Stage::Implementation];
	}

	if ID.contains("Manual") {
		return vec![Stage::Manual];
	}

	if ID == "Maintain.Registry" {
		return vec![Stage::RegistryProjectionPublish];
	}

	match Entry.Kind {
		Graph::Entry_Kind::Generator => vec![Stage::Codegen],

		Graph::Entry_Kind::Derivation => vec![Stage::Derivations],

		Graph::Entry_Kind::Artifact => vec![Stage::Codegen],
	}
}

use bbtree::unsync::BBTreeSet;

use crate::Build::Pipeline::Stage;
