//! # Build::Order: one typed build-stage and producer dependency order
//!
//! ## Contract
//!
//! - `Build(Root)` / `Build_From(Map)` derive the one build-order graph from
//!   the ownership map (`Ownership::Collect::Build`): producer nodes and edges
//!   come from generation-ledger `Inputs`/`Outputs`, and stage nodes and edges
//!   come from the typed stage declarations plus those same declarations.
//! - `Check(Root)` / `Check_Map(Map)` reject blocking findings (a producer or
//!   stage dependency cycle, or a generated input with no producer/stage owner
//!   outside the shrink-only legacy ratchet) before any emit runs.
//! - `Sort_Producers(Graph, Preferred)` returns a deterministic topological
//!   producer order, preserving `Preferred` order among independent nodes and
//!   always placing aggregate producers (for example `Maintain.Provenance`)
//!   after every producer whose outputs they digest.
//! - `Stages(Pipeline, Map)` returns the ordered typed stages for one pipeline
//!   (`Export` or `Legacy`) derived from declared stage inputs/outputs; it
//!   replaces hand-ordered stage lists in build callers.
//! - Distinct-owner contract: `Build::Order` is the build-ordering owner
//!   (`Land.BuildOrder/1`), not a second semantic stage table.
//!   `Build::Pipeline` owns the 13 semantic build/regenerate/watch stages
//!   (`Stage` enum) and their checkpoints; `Build::Order` owns producer
//!   dependency ordering and the Export/Legacy procedure stage sequences
//!   (`Pipeline::{Export, Legacy}`) derived from declared selectors. The two
//!   stage-id namespaces are disjoint: Order stage ids (`resolve`,
//!   `extract-facts`, `derive`, `compile`, `stage`, `build`, `package`,
//!   `verify`, `settle`, `prepare`, `execute`, `size`) never resolve through
//!   `Build::Pipeline::Stage::From_ID`. `extract-facts` and `derive` are
//!   producer-scheduling labels (Rest fact producers vs derivation producers),
//!   not the semantic `Facts`/`Derivations` stages. The `Stage_*` constants in
//!   this module are the one source for Order stage ids used by the Export and
//!   Legacy declarations, `Producer_Stage`, `Build::Coordinator` and the
//!   `Build::Driver::CLI::Resolve::Build` legacy dispatch. `Build::Pipeline`
//!   calls `Build::Order::Check` in its `OrderCheck` stage and
//!   `Build::Order::Sort_Producers` in `Derivations`, and shares the one
//!   `Topological_Order` stage-ordering helper; neither owner derives its stage
//!   table from the other (that would invert the dependency or conflate
//!   producer scheduling with semantic stages).
//! - `Validate(Options)` is the `Validate::Registry` adapter: blocking findings
//!   are errors, accepted legacy findings are warnings.
//! - An allowlisted duplicate-producer output (`Registry::Overlaps()`) written
//!   by both producers of a read-modify-write pair does not create a producer
//!   ordering edge; every other input/output match still does. The registry
//!   allowlists no path: a second producer of a Rest fact input such as
//!   `Element/Mountain/tauri.conf.json` is refused, not masked.
//! - `MUST` derive every edge from declarations or the ownership map except
//!   allowlisted duplicate-producer read-modify-write paths; the only authored
//!   facts are stage input/output selectors, stage read-only flags and the
//!   aggregate-producer classification (`Maintain.Provenance`).
//! - `MUST NOT` write or emit anything; callers run `Check` before emit.
//!
//! ## Limits
//!
//! - Dependency matching is declaration-level (`Inputs`/`Outputs` selectors,
//!   including `*` and `**` patterns), not a call-graph proof of what a
//!   generator reads at runtime.
//! - Legacy ownership findings accepted by `Ownership::Ratchet` stay visible as
//!   non-blocking findings; new findings block until their owner migrates them
//!   or explicitly ratchets them.
//! - Build-order stage ids are procedure/scheduling ids, not semantic
//!   `Build::Pipeline::Stage` ids; callers select semantic stages through
//!   `Build::Pipeline::Stage::From_ID`, never through Order stage ids.

/// Build-order graph schema tag.
pub const Schema: &str = "Land.BuildOrder/1";

/// Finding: a producer or stage dependency cycle.
pub const Finding_Cycle: &str = "DependencyCycle";

/// Finding: a generated input has no producer or stage output owner.
pub const Finding_Unowned_Artifact: &str = "UnownedArtifact";

/// The two build-order procedure pipelines ordered by this owner: `Export`
/// (export procedure stages) and `Legacy` (legacy profile stages). Distinct
/// from `Build::Pipeline` and its `Selection::{Build, Regenerate}` semantic
/// surfaces.
///
/// One authored closed-family declaration; the stable spellings, `ALL` order
/// and parser text are generated from the variant list.
Common::Notice::Define_Closed_Enum!(
	Pipeline,
	Labels = ["export", "legacy"],
	Export,
	Legacy
);

impl Pipeline {
	/// Every pipeline in deterministic order.
	pub fn All() -> [Pipeline; 2] {
		Self::ALL.try_into().expect("two build-order pipelines")
	}
}

const _: () = assert!(Pipeline::ALL.len() == 2);

/// One build-order finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
	/// `DependencyCycle` or `UnownedArtifact`.
	pub Kind: String,

	/// `Producer`, `Stage/export` or `Stage/legacy`.
	pub Layer: String,

	/// Producer or stage id involved.
	pub Subject: String,

	/// Exact detail naming the cycle members or the unowned generated input.
	pub Detail: String,

	/// Whether this finding refuses emit; false means accepted legacy debt.
	pub Blocking: bool,
}

/// One dependency edge: `From` must run before `To`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dependency {
	/// `Producer`, `export` or `legacy`.
	pub Layer: String,

	/// Producer or stage that must run first.
	pub From: String,

	/// Producer or stage that depends on `From`.
	pub To: String,

	/// Matched artifact/input token that proves the edge.
	pub Artifact: String,
}

/// One producer node in dependency order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Producer_Node {
	/// Producer id from the generation ledger.
	pub ID: String,

	/// Owner Element/crate.
	pub Owner: String,

	/// Build stage that owns this producer (`facts` or `derive`).
	pub Stage: String,

	/// Topological rank (0 runs first).
	pub Rank: usize,

	/// Producer ids that must run before this one.
	pub Depends_On: Vec<String>,

	/// Declared source-of-truth inputs.
	pub Inputs: Vec<String>,

	/// Declared generated outputs.
	pub Outputs: Vec<String>,
}

/// One build stage in derived order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stage {
	/// Stable build-order stage id (`resolve`, `extract-facts`, `derive`,
	/// `prepare`, ...); a build-order namespace id, not a
	/// `Build::Pipeline::Stage` id.
	pub ID: String,

	/// `export` or `legacy`.
	pub Pipeline: String,

	/// Whether the stage is read-only for coordinator Check mode.
	pub Read_Only: bool,

	/// Topological rank within its pipeline (0 runs first).
	pub Rank: usize,

	/// Stage ids that must run before this one.
	pub Depends_On: Vec<String>,

	/// Producers scheduled by this stage.
	pub Producers: Vec<String>,

	/// Declared and derived input selectors.
	pub Inputs: Vec<String>,

	/// Declared and derived output selectors.
	pub Outputs: Vec<String>,
}

/// The complete derived build-order graph (`Land.BuildOrder/1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graph {
	/// Graph schema tag.
	pub Schema: String,

	/// Producer nodes in topological order.
	pub Producers: Vec<Producer_Node>,

	/// Every pipeline's stages in derived order.
	pub Stages: Vec<Stage>,

	/// Every producer and stage dependency edge.
	pub Dependencies: Vec<Dependency>,

	/// Every cycle/unowned finding, blocking or ratcheted.
	pub Findings: Vec<Finding>,
}

impl Graph {
	/// Topological rank of one producer id, when present.
	pub fn Rank_Of(&self, ID: &str) -> Option<usize> {
		self.Producers.iter().find(|Each| Each.ID == ID).map(|Each| Each.Rank)
	}

	/// Producer ids in topological order (alphabetical tie-break).
	pub fn Producer_Order(&self) -> Vec<String> {
		let mut Nodes = self.Producers.clone();

		Nodes.sort_by_key(|Each| Each.Rank);

		Nodes.into_iter().map(|Each| Each.ID).collect()
	}

	/// Ordered stages of one pipeline.
	pub fn Stage_Order(&self, Pipeline: Pipeline) -> Vec<Stage> {
		let Name = Pipeline.As_Str();

		let mut Stages: Vec<Stage> = self
			.Stages
			.iter()
			.filter(|Each| Each.Pipeline == Name)
			.cloned()
			.collect();

		Stages.sort_by_key(|Each| Each.Rank);

		Stages
	}

	/// Every blocking finding.
	pub fn Blocking(&self) -> Vec<&Finding> {
		self.Findings.iter().filter(|Each| Each.Blocking).collect()
	}

	/// Whether no finding blocks emit.
	pub fn Accepts(&self) -> bool {
		!self.Findings.iter().any(|Each| Each.Blocking)
	}
}

struct Stage_Declaration {
	ID: &'static str,

	Pipeline: Pipeline,

	Inputs: &'static [&'static str],

	Outputs: &'static [&'static str],

	Read_Only: bool,

	From_Producers: bool,
}

/// Producers that digest every other producer's outputs and therefore run
/// after every producer with declared outputs.
const Aggregate_Producers: &[&str] = &["Maintain.Provenance"];

/// Export build-order stage ids owned by `Pipeline::Export`, in declaration
/// order. These are build-order procedure/scheduling ids, not
/// `Build::Pipeline::Stage` ids; `Stage_Extract_Facts` and `Stage_Derive`
/// schedule Rest fact producers and derivation producers respectively, not the
/// semantic `Facts`/`Derivations` stages.
pub const Stage_Resolve: &str = "resolve";

/// Export build-order stage id that schedules Rest fact producers.
pub const Stage_Extract_Facts: &str = "extract-facts";

/// Export build-order stage id that schedules derivation producers.
pub const Stage_Derive: &str = "derive";

/// Export build-order stage id that compiles the product tree.
pub const Stage_Compile: &str = "compile";

/// Export build-order stage id that stages the compiled product.
pub const Stage_Stage: &str = "stage";

/// Export build-order stage id that builds the Tauri/Cargo product.
pub const Stage_Build: &str = "build";

/// Export and Legacy build-order stage id that packages the built artifact.
pub const Stage_Package: &str = "package";

/// Export build-order stage id that verifies the packaged artifact/store.
pub const Stage_Verify: &str = "verify";

/// Export build-order stage id that settles the procedure receipt.
pub const Stage_Settle: &str = "settle";

/// Legacy build-order stage ids owned by `Pipeline::Legacy`, in declaration
/// order. `Build::Coordinator::Vocabulary::Stage_Kind::From_Legacy_Stage::Fn` and
/// `Build::Driver::CLI::Resolve::Build` dispatch these constants; the order
/// itself stays owned by this module.
pub const Stage_Prepare: &str = "prepare";

/// Legacy build-order stage id that runs the legacy build command.
pub const Stage_Execute: &str = "execute";

/// Legacy build-order stage id that reports built part sizes.
pub const Stage_Size: &str = "size";

/// Deterministic topological order of stage indices: `Predecessors[To]`
/// lists the indices that must run before `To`, `Priority[Index]` is the
/// declaration-order tie-break (lower runs first), and the index breaks ties.
/// Returns the ordered indices and the cyclic indices in index order. One
/// ordering helper shared by `Build::Order`'s Export/Legacy stage DAGs and
/// `Build::Pipeline`'s semantic stage DAG; each owner keeps its own stage
/// declarations and dependency source.
pub(crate) fn Topological_Order(
	Predecessors: &[Vec<usize>],

	Priority: &[usize],
) -> (Vec<usize>, Vec<usize>) {
	let Count = Predecessors.len();

	let mut Indegree: Vec<usize> = vec![0; Count];

	let mut Dependents: Vec<Vec<usize>> = vec![Vec::new(); Count];

	for To in 0..Count {
		let mut Seen: BBTreeSet<usize> = BBTreeSet::new();

		for From in &Predecessors[To] {
			if *From < Count && *From != To && Seen.insert(*From) {
				Indegree[To] += 1;

				Dependents[*From].push(To);
			}
		}
	}

	let Key = |Index: usize| -> (usize, usize) {
		(Priority.get(Index).copied().unwrap_or(Index), Index)
	};

	let mut Ready: BBTreeSet<(usize, usize)> = BBTreeSet::new();

	for Index in 0..Count {
		if Indegree[Index] == 0 {
			Ready.insert(Key(Index));
		}
	}

	let mut Ordered: Vec<usize> = Vec::new();

	while let Some((_, Index)) = Ready.iter().next().copied() {
		Ready.remove(&Key(Index));

		Ordered.push(Index);

		for Next in &Dependents[Index] {
			if Indegree[*Next] > 0 {
				Indegree[*Next] -= 1;
			}

			if Indegree[*Next] == 0 {
				Ready.insert(Key(*Next));
			}
		}
	}

	let Cyclic: Vec<usize> =
		(0..Count).filter(|Index| !Ordered.contains(Index)).collect();

	(Ordered, Cyclic)
}

/// Derive the build-order graph for one Land root.
pub fn Build(Root: &Path) -> Result<Graph, String> {
	let Map = crate::Ownership::Collect::Build(Root)?;

	Build_From(&Map)
}

/// Derive the build-order graph from one ownership map.
pub fn Build_From(Map: &Model::Map) -> Result<Graph, String> {
	let Overlaps: Vec<String> = ::GeneratorRegistry::Ledger::Overlaps::Fn()
		.iter()
		.map(|Each| Clean_Output(Each))
		.collect();

	Build_From_Overlaps(Map, &Overlaps)
}

/// Derive the build-order graph with an explicit duplicate-producer allowlist.
fn Build_From_Overlaps(
	Map: &Model::Map,

	Overlaps: &[String],
) -> Result<Graph, String> {
	let IDs: Vec<String> =
		Map.Producers.iter().map(|Each| Each.ID.clone()).collect();

	let ID_Set: BBTreeSet<String> = IDs.iter().cloned().collect();

	let mut Depends: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for ID in &IDs {
		Depends.insert(ID.clone(), BBTreeSet::new());
	}

	let mut Edge_Artifacts: BBTreeMap<(String, String), BBTreeSet<String>> =
		BBTreeMap::new();

	for To in &Map.Producers {
		for Raw_Input in &To.Inputs {
			let Input = Normalize_Input(Raw_Input);

			if Input.is_empty() {
				continue;
			}

			for From in &Map.Producers {
				if From.ID == To.ID {
					continue;
				}

				for Raw_Output in &From.Outputs {
					if Selector_Matches(&Producer_Output(Raw_Output), &Input) {
						if Shares_Allowlisted_Output(Raw_Output, To, Overlaps) {
							continue;
						}

						if let Some(Set) = Depends.get_mut(&To.ID) {
							Set.insert(From.ID.clone());
						}

						Edge_Artifacts
							.entry((From.ID.clone(), To.ID.clone()))
							.or_default()
							.insert(Input.clone());
					}
				}
			}
		}
	}

	for Aggregate in Aggregate_Producers {
		if !ID_Set.contains(*Aggregate) {
			continue;
		}

		for From in &Map.Producers {
			if From.ID.as_str() == *Aggregate || From.Outputs.is_empty() {
				continue;
			}

			if let Some(Set) = Depends.get_mut(*Aggregate) {
				Set.insert(From.ID.clone());
			}

			Edge_Artifacts
				.entry((From.ID.clone(), Aggregate.to_string()))
				.or_default()
				.insert(String::from("<aggregate>"));
		}
	}

	let (Order, Cyclic) = Topo_Producers(&IDs, &Depends, &[]);

	let mut Findings: Vec<Finding> = Vec::new();

	if !Cyclic.is_empty() {
		Findings.push(Finding {
			Kind: Finding_Cycle.to_string(),

			Layer: String::from("Producer"),

			Subject: Cyclic.join(", "),

			Detail: format!(
				"producer dependency cycle among {}",
				Cyclic.join(", ")
			),

			Blocking: true,
		});
	}

	let Rank_By_ID: BBTreeMap<String, usize> = Order
		.iter()
		.enumerate()
		.map(|(Index, ID)| (ID.clone(), Index))
		.collect();

	let mut Nodes: Vec<Producer_Node> = Vec::new();

	for ID in &Order {
		if let Some(Producer) = Map.Producers.iter().find(|Each| &Each.ID == ID)
		{
			let Depends_On: Vec<String> = Depends
				.get(ID)
				.map(|Each| Each.iter().cloned().collect())
				.unwrap_or_default();

			Nodes.push(Producer_Node {
				ID: Producer.ID.clone(),

				Owner: Producer.Owner.clone(),

				Stage: Producer_Stage(Producer).to_string(),

				Rank: *Rank_By_ID.get(ID).unwrap_or(&0),

				Depends_On,

				Inputs: Producer.Inputs.clone(),

				Outputs: Producer.Outputs.clone(),
			});
		}
	}

	let mut Dependencies: Vec<Dependency> = Vec::new();

	for ((From, To), Artifacts) in &Edge_Artifacts {
		for Artifact in Artifacts {
			Dependencies.push(Dependency {
				Layer: String::from("Producer"),

				From: From.clone(),

				To: To.clone(),

				Artifact: Artifact.clone(),
			});
		}
	}

	let mut Stages: Vec<Stage> = Vec::new();

	for Pipeline in Pipeline::All() {
		let (Ordered_Stages, Stage_Dependencies, Stage_Findings) =
			Resolve_Stages(Pipeline, Some(Map));

		Findings.extend(Stage_Findings);

		Stages.extend(Ordered_Stages);

		Dependencies.extend(Stage_Dependencies);
	}

	let Stage_Outputs: Vec<String> =
		Stages.iter().flat_map(|Each| Each.Outputs.iter().cloned()).collect();

	for Producer in &Map.Producers {
		for Raw in &Producer.Inputs {
			if !Looks_Generated(Raw) {
				continue;
			}

			let Input = Normalize_Input(Raw);

			if Input.is_empty() {
				continue;
			}

			let Covered_By_Stage = Stage_Outputs
				.iter()
				.any(|Output| Selector_Matches(Output, &Input));

			if Map.Producers.iter().any(|Each| {
				Each.Outputs.iter().any(|Raw_Output| {
					Selector_Matches(&Clean_Output(Raw_Output), &Input)
				})
			}) || Covered_By_Stage
			{
				continue;
			}

			let Matched: Vec<&Model::Artifact> = Map
				.Artifacts
				.iter()
				.filter(|Each| Artifact_Matches_Input(*Each, &Input))
				.collect();

			if Matched.is_empty() {
				if Looks_File(&Input) {
					let Accepted = Ratchet_Accepts(&Input);

					Findings.push(Finding {
						Kind: Finding_Unowned_Artifact.to_string(),

						Layer: String::from("Producer"),

						Subject: Producer.ID.clone(),

						Detail: format!(
							"input `{Raw}` names generated path `{Input}` with \
							 no producer or stage output{}",
							if Accepted { " (ratcheted legacy)" } else { "" }
						),

						Blocking: !Accepted,
					});
				}

				continue;
			}

			for Artifact in Matched {
				if Artifact.Declared {
					continue;
				}

				let Accepted = Ratchet_Accepts(&Artifact.Path);

				Findings.push(Finding {
					Kind: Finding_Unowned_Artifact.to_string(),

					Layer: String::from("Producer"),

					Subject: Producer.ID.clone(),

					Detail: format!(
						"input `{Raw}` names unowned artifact `{}`{}",
						Artifact.Path,
						if Accepted { " (ratcheted legacy)" } else { "" }
					),

					Blocking: !Accepted,
				});
			}
		}
	}

	Findings.sort();

	Findings.dedup();

	Dependencies.sort();

	Dependencies.dedup();

	Ok(Graph {
		Schema: Schema.to_string(),

		Producers: Nodes,

		Stages,

		Dependencies,

		Findings,
	})
}

/// Build and reject every blocking ordering finding.
pub fn Check(Root: &Path) -> Result<Graph, String> {
	Reject_Blocking(Build(Root)?)
}

/// Build from one map and reject every blocking ordering finding.
pub fn Check_Map(Map: &Model::Map) -> Result<Graph, String> {
	Reject_Blocking(Build_From(Map)?)
}

/// Gate-compatible adapter: `Ok(())` when no ordering finding blocks.
pub fn Fn(Root: &Path) -> Result<(), String> { Check(Root).map(|_| ()) }

/// Return the ordered typed stages of one pipeline.
pub fn Stages(
	Pipeline: Pipeline,

	Map: Option<&Model::Map>,
) -> Result<Vec<Stage>, String> {
	let (Stages, _Dependencies, Findings) = Resolve_Stages(Pipeline, Map);

	let Blocking: Vec<&Finding> =
		Findings.iter().filter(|Each| Each.Blocking).collect();

	if Blocking.is_empty() {
		return Ok(Stages);
	}

	let Lines: Vec<String> = Blocking
		.iter()
		.map(|Each| {
			format!("[{}] {}: {}", Each.Kind, Each.Subject, Each.Detail)
		})
		.collect();

	Err(format!(
		"build order stage {}: {}",
		Pipeline.As_Str(),
		Lines.join("; ")
	))
}

/// Deterministic topological producer order; `Preferred` preserves the order
/// of independent producers (for example catalog order) and unknown preferred
/// ids are appended after graph nodes.
pub fn Sort_Producers(Graph: &Graph, Preferred: &[String]) -> Vec<String> {
	let IDs: Vec<String> =
		Graph.Producers.iter().map(|Each| Each.ID.clone()).collect();

	let Depends: BBTreeMap<String, BBTreeSet<String>> = Graph
		.Producers
		.iter()
		.map(|Each| {
			(
				Each.ID.clone(),
				Each.Depends_On.iter().cloned().collect::<BBTreeSet<_>>(),
			)
		})
		.collect();

	let (mut Order, _Cyclic) = Topo_Producers(&IDs, &Depends, Preferred);

	for ID in Preferred {
		if !Order.iter().any(|Each| Each == ID) {
			Order.push(ID.clone());
		}
	}

	Order
}

/// Run the build-order validator and classify findings by blocking status.
pub fn Validate(
	Options: &::ValidateModel::Options::ValidateModelOptionsRow,
) -> ::ValidateModel::Report::Report {
	let Root = Options.Root_Path();

	let mut Report = ::ValidateModel::Report::Report::New("build-order");

	match Build(&Root) {
		Err(Error) => Report.Error("build build-order graph", &Error),

		Ok(Graph) => {
			let Blocking: Vec<&Finding> = Graph.Blocking();

			for Finding in &Graph.Findings {
				let Check = format!(
					"build-order {} [{}]",
					Finding.Subject, Finding.Kind
				);

				let Detail = format!(
					"{} {}: {}",
					Finding.Layer, Finding.Subject, Finding.Detail
				);

				if Finding.Blocking {
					Report.Error(&Check, &Detail);
				} else {
					Report.Warn(&Check, &Detail);
				}
			}

			if Blocking.is_empty() {
				Report.Pass(
					"every producer and stage dependency is declared, acyclic \
					 and owned",
					&format!(
						"producers={} stages={} dependencies={} \
						 ratcheted-findings={}",
						Graph.Producers.len(),
						Graph.Stages.len(),
						Graph.Dependencies.len(),
						Graph.Findings.len() - Blocking.len(),
					),
				);
			} else {
				Report.Info(
					"remove the cycle or unowned generated input, or migrate \
					 the owner; never widen the legacy ratchet silently",
					"Maintain Ownership",
				);
			}
		},
	}

	Report
}

fn Reject_Blocking(Graph: Graph) -> Result<Graph, String> {
	let Blocking: Vec<&Finding> = Graph.Blocking();

	if Blocking.is_empty() {
		return Ok(Graph);
	}

	let Lines: Vec<String> = Blocking
		.iter()
		.map(|Each| {
			format!(
				"[{}] {} {}: {}",
				Each.Kind, Each.Layer, Each.Subject, Each.Detail
			)
		})
		.collect();

	Err(format!(
		"build order: {} blocking finding(s): {}",
		Blocking.len(),
		Lines.join("; ")
	))
}

fn Resolve_Stages(
	Pipeline: Pipeline,

	Map: Option<&Model::Map>,
) -> (Vec<Stage>, Vec<Dependency>, Vec<Finding>) {
	let Declarations: &[Stage_Declaration] = match Pipeline {
		Pipeline::Export => {
			let Eliminated: &[Stage_Declaration] = &[
				Stage_Declaration {
					ID: Stage_Resolve,

					Pipeline: Pipeline::Export,

					Inputs: &[
						"Element/Maintain/Configuration/Source/Registry.rs",
						"Element/Maintain/Configuration/Source/Registry",
						"Element/Maintain/GeneratorRegistry/Source",
					],

					Outputs: &["Stage/Export/resolve"],

					Read_Only: true,

					From_Producers: false,
				},
				Stage_Declaration {
					ID: Stage_Extract_Facts,

					Pipeline: Pipeline::Export,

					Inputs: &[
						"Stage/Export/resolve",
						"Element/Maintain/Configuration/Source/Registry.rs",
						"Element/Maintain/GeneratorRegistry/Source",
						"Element/Maintain/Configuration/Source/Registry",
						"Dependency/Microsoft/Dependency/Editor/**",
					],

					Outputs: &[Common::Profile::Layout::Build::StoreFile::Const],

					Read_Only: true,

					From_Producers: false,
				},
				Stage_Declaration {
					ID: Stage_Derive,

					Pipeline: Pipeline::Export,

					Inputs: &["Stage/Export/resolve", Common::Profile::Layout::Build::StoreFile::Const],

					Outputs: &["Stage/Export/derive"],

					Read_Only: true,

					From_Producers: true,
				},
				Stage_Declaration {
					ID: Stage_Compile,

					Pipeline: Pipeline::Export,

					Inputs: &[
						"Stage/Export/derive",
						"Element/**/Generated/**",
						"Element/**/Source/Generated/**",
						".config/land/generated/**",
					],

					Outputs: &["Stage/Export/compile"],

					Read_Only: false,

					From_Producers: false,
				},
				Stage_Declaration {
					ID: Stage_Stage,

					Pipeline: Pipeline::Export,

					Inputs: &["Stage/Export/compile"],

					Outputs: &["Stage/Export/stage"],

					Read_Only: false,

					From_Producers: false,
				},
				Stage_Declaration {
					ID: Stage_Build,

					Pipeline: Pipeline::Export,

					Inputs: &["Stage/Export/stage"],

					Outputs: &["Stage/Export/build"],

					Read_Only: false,

					From_Producers: false,
				},
				Stage_Declaration {
					ID: Stage_Package,

					Pipeline: Pipeline::Export,

					Inputs: &["Stage/Export/build"],

					Outputs: &["Stage/Export/package"],

					Read_Only: false,

					From_Producers: false,
				},
				Stage_Declaration {
					ID: Stage_Verify,

					Pipeline: Pipeline::Export,

					Inputs: &["Stage/Export/package", Common::Profile::Layout::Build::StoreFile::Const],

					Outputs: &["Stage/Export/verify"],

					Read_Only: true,

					From_Producers: false,
				},
				Stage_Declaration {
					ID: Stage_Settle,

					Pipeline: Pipeline::Export,

					Inputs: &["Stage/Export/verify"],

					Outputs: &["Stage/Export/settle"],

					Read_Only: false,

					From_Producers: false,
				},
			];

			Eliminated
		},

		Pipeline::Legacy => {
			let Eliminated: &[Stage_Declaration] = &[
				Stage_Declaration {
					ID: Stage_Prepare,

					Pipeline: Pipeline::Legacy,

					Inputs: &[],

					Outputs: &["Stage/Legacy/prepare"],

					Read_Only: false,

					From_Producers: false,
				},
				Stage_Declaration {
					ID: Stage_Execute,

					Pipeline: Pipeline::Legacy,

					Inputs: &["Stage/Legacy/prepare"],

					Outputs: &["Stage/Legacy/execute"],

					Read_Only: false,

					From_Producers: false,
				},
				Stage_Declaration {
					ID: Stage_Size,

					Pipeline: Pipeline::Legacy,

					Inputs: &["Stage/Legacy/execute"],

					Outputs: &["Stage/Legacy/size"],

					Read_Only: true,

					From_Producers: false,
				},
				Stage_Declaration {
					ID: Stage_Package,

					Pipeline: Pipeline::Legacy,

					Inputs: &["Stage/Legacy/execute"],

					Outputs: &["Stage/Legacy/package"],

					Read_Only: false,

					From_Producers: false,
				},
			];

			Eliminated
		},
	};

	let mut Specs: Vec<(usize, &Stage_Declaration, Vec<String>, Vec<String>)> =
		Vec::new();

	for (Index, Decl) in Declarations.iter().enumerate() {
		let mut Inputs: Vec<String> =
			Decl.Inputs.iter().map(|Each| Each.to_string()).collect();

		let mut Outputs: Vec<String> =
			Decl.Outputs.iter().map(|Each| Each.to_string()).collect();

		if Decl.From_Producers {
			if let Some(Map) = Map {
				for Producer in &Map.Producers {
					for Raw in &Producer.Inputs {
						let Normalized = Normalize_Input(Raw);

						if !Normalized.is_empty() {
							Inputs.push(Normalized);
						}
					}

					for Raw in &Producer.Outputs {
						let Normalized = Clean_Output(Raw);

						if !Normalized.is_empty() {
							Outputs.push(Normalized);
						}
					}
				}
			}
		}

		Inputs.sort();

		Inputs.dedup();

		Outputs.sort();

		Outputs.dedup();

		Specs.push((Index, Decl, Inputs, Outputs));
	}

	let mut Depends: Vec<BBTreeSet<String>> =
		vec![BBTreeSet::new(); Specs.len()];

	let mut Edge_Artifacts: BBTreeMap<(String, String), BBTreeSet<String>> =
		BBTreeMap::new();

	for From_Index in 0..Specs.len() {
		for To_Index in 0..Specs.len() {
			if From_Index == To_Index {
				continue;
			}

			let From_ID = Specs[From_Index].1.ID;

			let To_ID = Specs[To_Index].1.ID;

			for Output in &Specs[From_Index].3 {
				for Input in &Specs[To_Index].2 {
					if Selector_Matches(Output, Input) {
						Depends[To_Index].insert(From_ID.to_string());

						Edge_Artifacts
							.entry((From_ID.to_string(), To_ID.to_string()))
							.or_default()
							.insert(Output.clone());
					}
				}
			}
		}
	}

	let Predecessors: Vec<Vec<usize>> = (0..Specs.len())
		.map(|To_Index| {
			Depends[To_Index]
				.iter()
				.filter_map(|Dep| {
					Specs.iter().position(|Each| Each.1.ID == Dep.as_str())
				})
				.filter(|From_Index| *From_Index != To_Index)
				.collect()
		})
		.collect();

	let Priority: Vec<usize> = (0..Specs.len()).collect();

	let (mut Ordered, Cyclic_Indices) =
		Topological_Order(&Predecessors, &Priority);

	let mut Findings: Vec<Finding> = Vec::new();

	let Cyclic: Vec<String> = Cyclic_Indices
		.iter()
		.map(|Index| Specs[*Index].1.ID.to_string())
		.collect();

	if !Cyclic.is_empty() {
		Findings.push(Finding {
			Kind: Finding_Cycle.to_string(),

			Layer: format!("Stage/{}", Pipeline.As_Str()),

			Subject: Cyclic.join(", "),

			Detail: format!(
				"{} stage dependency cycle among {}",
				Pipeline.As_Str(),
				Cyclic.join(", ")
			),

			Blocking: true,
		});

		for Index in 0..Specs.len() {
			if !Ordered.contains(&Index) {
				Ordered.push(Index);
			}
		}
	}

	let mut Stages: Vec<Stage> = Vec::new();

	for (Rank, Index) in Ordered.iter().enumerate() {
		let (_, Decl, Inputs, Outputs) = &Specs[*Index];

		let Producers: Vec<String> = if Pipeline == Pipeline::Export {
			Map.map(|Map| {
				Map.Producers
					.iter()
					.filter(|Producer| Producer_Stage(Producer) == Decl.ID)
					.map(|Producer| Producer.ID.clone())
					.collect()
			})
			.unwrap_or_default()
		} else {
			Vec::new()
		};

		let Depends_On: Vec<String> = Depends[*Index].iter().cloned().collect();

		Stages.push(Stage {
			ID: Decl.ID.to_string(),

			Pipeline: Pipeline.As_Str().to_string(),

			Read_Only: Decl.Read_Only,

			Rank,

			Depends_On,

			Producers,

			Inputs: Inputs.clone(),

			Outputs: Outputs.clone(),
		});
	}

	let mut Dependencies: Vec<Dependency> = Vec::new();

	for ((From, To), Artifacts) in &Edge_Artifacts {
		for Artifact in Artifacts {
			Dependencies.push(Dependency {
				Layer: Pipeline.As_Str().to_string(),

				From: From.clone(),

				To: To.clone(),

				Artifact: Artifact.clone(),
			});
		}
	}

	(Stages, Dependencies, Findings)
}

fn Topo_Producers(
	IDs: &[String],

	Depends: &BBTreeMap<String, BBTreeSet<String>>,

	Preferred: &[String],
) -> (Vec<String>, Vec<String>) {
	let ID_Set: BBTreeSet<String> = IDs.iter().cloned().collect();

	let Position = |ID: &str| -> usize {
		if let Some(Index) = Preferred.iter().position(|Each| Each == ID) {
			return Index;
		}

		Preferred.len() + IDs.iter().position(|Each| Each == ID).unwrap_or(0)
	};

	let mut Indegree: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Dependents: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for ID in IDs {
		Indegree.insert(ID.clone(), 0);

		Dependents.entry(ID.clone()).or_default();
	}

	for ID in IDs {
		if let Some(Set) = Depends.get(ID) {
			for Dep in Set {
				if !ID_Set.contains(Dep) || Dep == ID {
					continue;
				}

				if let Some(Count) = Indegree.get_mut(ID) {
					*Count += 1;
				}

				Dependents.entry(Dep.clone()).or_default().push(ID.clone());
			}
		}
	}

	let mut Ready: BBTreeSet<(usize, String)> = BBTreeSet::new();

	for ID in IDs {
		if Indegree.get(ID).copied().unwrap_or(0) == 0 {
			Ready.insert((Position(ID), ID.clone()));
		}
	}

	let mut Order: Vec<String> = Vec::new();

	while let Some((_, ID)) = Ready.iter().next().cloned() {
		Ready.remove(&(Position(&ID), ID.clone()));

		Order.push(ID.clone());

		if let Some(Next) = Dependents.get(&ID) {
			for Dependent in Next {
				if let Some(Count) = Indegree.get_mut(Dependent) {
					if *Count > 0 {
						*Count -= 1;
					}

					if *Count == 0 {
						Ready.insert((Position(Dependent), Dependent.clone()));
					}
				}
			}
		}
	}

	let mut Cyclic: Vec<String> = IDs
		.iter()
		.filter(|Each| !Order.iter().any(|Done| Done == *Each))
		.cloned()
		.collect();

	Cyclic.sort();

	for ID in &Cyclic {
		Order.push(ID.clone());
	}

	(Order, Cyclic)
}

fn Normalize_Input(Raw: &str) -> String {
	let mut Text = Raw.trim();

	if Text.ends_with(')') {
		if let Some(Open) = Text.rfind('(') {
			Text = Text[..Open].trim_end();
		}
	}

	Hosted::Path::Slash::Fn(Text).trim_end_matches('/').to_string()
}

fn Clean_Output(Raw: &str) -> String {
	let Base = Raw.split('#').next().unwrap_or(Raw).trim();

	Hosted::Path::Slash::Fn(Base.trim_end_matches('/'))
}

/// Whether the matched producer output is an allowlisted duplicate-producer
/// path that the dependent producer also writes: both producers read and write
/// the shared output, so the read is a read-modify-write, not an ordering edge.
fn Shares_Allowlisted_Output(
	Raw_Output: &str,

	To: &Model::Producer,

	Overlaps: &[String],
) -> bool {
	let Output = Clean_Output(Raw_Output);

	if !Overlaps.iter().any(|Each| Each == &Output) {
		return false;
	}

	To.Outputs.iter().any(|Raw_To_Output| Clean_Output(Raw_To_Output) == Output)
}

/// The selector key of one producer output: a store row kind keeps its `#Kind`
/// suffix so it is distinct from the whole store; every other output keeps the
/// file path only.
fn Producer_Output(Raw: &str) -> String {
	let Trimmed = Raw.trim();

	if Common::Profile::Layout::Build::StoreFile::Has_Selector(Trimmed) {
		return Hosted::Path::Slash::Fn(Trimmed);
	}

	Clean_Output(Trimmed)
}

fn Selector_Matches(Output: &str, Input: &str) -> bool {
	let Output = Output.trim();

	let Input = Input.trim();

	if Output.is_empty() || Input.is_empty() {
		return false;
	}

	// Store row-kind granularity: a derived row publisher satisfies only the
	// same row-kind input, never an unqualified whole-store input; a
	// whole-store publisher satisfies both the whole store and any row kind.
	if let Some((Out_File, Out_Kind)) = Output.split_once('#') {
		if Out_File == Common::Profile::Layout::Build::StoreFile::Const {
			return match Input.split_once('#') {
				Some((In_File, In_Kind)) => {
					In_File == Out_File && In_Kind == Out_Kind
				},

				None => false,
			};
		}
	}

	if let Some((In_File, In_Kind)) = Input.split_once('#') {
		if In_File == Common::Profile::Layout::Build::StoreFile::Const {
			return match Output.split_once('#') {
				Some((Out_File, Out_Kind)) => {
					Out_File == In_File && Out_Kind == In_Kind
				},

				None => Output == In_File,
			};
		}
	}

	if Output == Input {
		return true;
	}

	if crate::Ownership::Collect::Input_Matches(Input, Output) {
		return true;
	}

	if crate::Ownership::Collect::Input_Matches(Output, Input) {
		return true;
	}

	false
}

fn Looks_Generated(Raw: &str) -> bool {
	Raw.contains("Generated/")
		|| Raw.contains("Generated\\")
		|| Raw.starts_with(Common::Profile::Layout::Build::GeneratedDirectory::Const)
		|| Common::Profile::Layout::Build::StoreFile::Starts_With_Store(Raw)
}

fn Looks_File(Path: &str) -> bool {
	let Name = Path.rsplit('/').next().unwrap_or(Path);

	Name.contains('.')
}

fn Artifact_Matches_Input(Artifact: &Model::Artifact, Input: &str) -> bool {
	let Path = Artifact.Path.as_str();

	if Path == Input {
		return true;
	}

	if Path.starts_with(&format!("{Input}/")) {
		return true;
	}

	if Input.contains('*') {
		return crate::Ownership::Collect::Input_Matches(Input, Path);
	}

	false
}

fn Ratchet_Accepts(Path: &str) -> bool {
	crate::Ownership::Ratchet::Accepts(
		crate::Ownership::Contract::Finding_Artifact_Without_Producer,
		Path,
		"",
		"",
	)
}

fn Producer_Stage(Producer: &Model::Producer) -> &'static str {
	if Producer.Owner == "Rest" || Producer.ID == "Maintain.RestFacts" {
		Stage_Extract_Facts
	} else {
		Stage_Derive
	}
}

#[cfg(test)]
mod Tests;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Ownership::Model;
