//! # Validate::Impact::Cross: cross-owner and cross-shard invalidation over the impact graph
//!
//! ## Contract
//!
//! - `Edge`: one deterministic cross-owner or cross-shard invalidation edge
//!   `From -> To` with the `Via` producers/families that carry the dependency;
//!   `To_JSON` renders `{from, to, via}`.
//! - `Shard_Dependencies_Of(<Graph>)`: shard-level dependency edges derived
//!   from the typed graph rows only: every producer maps the knowledge shards
//!   of its declared section inputs to the shards of its declared section
//!   outputs, and every `Rest::Fact::Family` maps its sections' shards to the
//!   shards of the producers it feeds. Edges are grouped per `(From, To)` with
//!   sorted `Via` labels and sorted by `(From, To)`; same-shard edges are
//!   omitted.
//! - `Owner_Dependencies_Of(<Graph>)`: owner-level dependency edges: the Rest
//!   fact owner maps through each fact family to the owner of every producer it
//!   feeds, and every producer maps to the owners of the producers consuming
//!   its outputs; grouped and sorted like shard edges.
//! - `Shard_Invalidation_Of(<Graph>, <Seeds>)` /
//!   `Owner_Invalidation_Of(<Graph>, <Entries>, <Seeds>)`: transitive closure
//!   over the dependency edges from the changed seeds (visited set,
//!   deterministic), returning the ordered impacted names and the triggered
//!   cross edges.
//! - `Owner_Label(<Entry>)`: the `Registry::Owners` owner whose root contains
//!   the entry source, else the entry's ledger domain (`Rest`, `Mountain`,
//!   `Store`, `tools`, ...).
//! - `MUST NOT` read files, add a second shard/owner taxonomy or a persisted
//!   table; `Store::Shard` through `Validate::Shard` and `Registry::Owners`
//!   stay the owners.
//!
//! ## Limits
//!
//! - Shard edges only cover section selectors (`Target/Knowledge.redb#...` or
//!   bare section names) and fact-family inputs; plain file inputs do not name
//!   a knowledge shard.
//! - Owner edges are advisory dependency reports; execution selection still
//!   comes from `Validate::Select` and `Build::Pipeline`.

/// Schema tag of the serialized impact closure.
pub const Closure_Schema: &str = "Land.ImpactClosure/1";

/// One deterministic cross-owner or cross-shard invalidation edge.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
	/// Upstream owner or shard whose change invalidates `To`.
	pub From: String,

	/// Downstream owner or shard invalidated by `From`.
	pub To: String,

	/// Sorted dependency carriers (producers, fact families, artifacts).
	pub Via: String,
}

impl Edge {
	/// The canonical JSON object `{from, to, via}`.
	pub fn To_JSON(&self) -> serde_json::Value {
		serde_json::json!({
			"from": self.From,
			"to": self.To,
			"via": self.Via,
		})
	}
}

/// The owner label of one generation-ledger entry: the `Registry::Owners`
/// owner whose root contains the source, else the ledger domain.
pub(crate) fn Owner_Label(Entry: &Graph::Entry) -> String {
	for Owner in ::GeneratorRegistry::Owner::Owners::Fn() {
		if Entry.Owner == Owner.Name
			|| crate::Validate::Select::Path_Matches(Entry.Source, Owner.Root)
		{
			return Owner.Name.to_string();
		}
	}

	if Entry.Owner.is_empty() {
		String::from("Unknown")
	} else {
		Entry.Owner.to_string()
	}
}

/// The ordered owner labels of the given impacted producers: `Registry::Owners`
/// order first, then the remaining labels sorted.
pub(crate) fn Owner_Labels(
	Entries: &[Graph::Entry],

	Producers: &[String],
) -> Vec<String> {
	let mut Set: BBTreeSet<String> = BBTreeSet::new();

	for ID in Producers {
		if let Some(Entry) = Entries.iter().find(|Each| Each.ID == ID.as_str())
		{
			Set.insert(Owner_Label(Entry));
		}
	}

	Ordered_Owners(&Set)
}

/// Deduplicate and order owner labels: `Registry::Owners` order first, then
/// the remaining labels sorted.
pub fn Ordered_Owners(Set: &BBTreeSet<String>) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Owner in ::GeneratorRegistry::Owner::Owners::Fn() {
		if Set.contains(Owner.Name) {
			Out.push(Owner.Name.to_string());
		}
	}

	for Each in Set {
		if !Out.contains(Each) {
			Out.push(Each.clone());
		}
	}

	Out
}

/// Shard-level dependency edges derived from the impact graph.
///
/// # Errors
///
/// Returns a message when the impact graph cannot be built.
pub fn Shard_Dependencies() -> Result<Vec<Edge>, String> {
	Ok(Shard_Dependencies_Of(&Graph::Graph::Build()?))
}

/// Shard-level dependency edges derived from one already-built graph.
pub fn Shard_Dependencies_Of(Impact_Graph: &Graph::Graph) -> Vec<Edge> {
	let Entries = Graph::Entries();

	let mut Map: BBTreeMap<(String, String), BBTreeSet<String>> =
		BBTreeMap::new();

	for Entry in &Entries {
		let Inputs = Selector_Shards(Entry.Inputs);

		let Outputs = Selector_Shards(Entry.Outputs);

		for From in &Inputs {
			for To in &Outputs {
				if From != To {
					Push(&mut Map, From, To, &format!("producer {}", Entry.ID));
				}
			}
		}
	}

	for Family in Rest::Fact::Family::Families() {
		let Family_Shards: BBTreeSet<String> = Family
			.Sections
			.iter()
			.flat_map(|Section| crate::Validate::Shard::Of_Section(Section))
			.collect();

		if Family_Shards.is_empty() {
			continue;
		}

		for Producer in Impact_Graph.Targets(
			Graph::Node_Kind::Fact_Family,
			Family.Name,
			Graph::Relation::Feeds,
			Graph::Node_Kind::Producer,
		) {
			let Some(Entry) = Entries.iter().find(|Each| Each.ID == Producer)
			else {
				continue;
			};

			let Outputs = Selector_Shards(Entry.Outputs);

			for From in &Family_Shards {
				for To in &Outputs {
					if From != To {
						Push(
							&mut Map,
							From,
							To,
							&format!(
								"fact family {} -> producer {}",
								Family.Name, Producer
							),
						);
					}
				}
			}
		}
	}

	Edges(Map)
}

/// Owner-level dependency edges derived from the impact graph.
///
/// # Errors
///
/// Returns a message when the impact graph cannot be built.
pub fn Owner_Dependencies() -> Result<Vec<Edge>, String> {
	Ok(Owner_Dependencies_Of(&Graph::Graph::Build()?))
}

/// Owner-level dependency edges derived from one already-built graph.
pub fn Owner_Dependencies_Of(Impact_Graph: &Graph::Graph) -> Vec<Edge> {
	let Entries = Graph::Entries();

	let mut Map: BBTreeMap<(String, String), BBTreeSet<String>> =
		BBTreeMap::new();

	for Family in Rest::Fact::Family::Families() {
		for Producer in Impact_Graph.Targets(
			Graph::Node_Kind::Fact_Family,
			Family.Name,
			Graph::Relation::Feeds,
			Graph::Node_Kind::Producer,
		) {
			let Some(Entry) = Entries.iter().find(|Each| Each.ID == Producer)
			else {
				continue;
			};

			let To = Owner_Label(Entry);

			if To != "Rest" {
				Push(
					&mut Map,
					"Rest",
					&To,
					&format!("fact family {}", Family.Name),
				);
			}
		}
	}

	for Entry in &Entries {
		let From = Owner_Label(Entry);

		let mut Targets: BBTreeSet<String> = BBTreeSet::new();

		for Other in &Entries {
			if Other.ID == Entry.ID {
				continue;
			}

			let Consumes = Entry.Outputs.iter().any(|Output| {
				Other.Inputs.iter().any(|Input| {
					crate::Validate::Select::Selector_Matches(Output, Input)
				})
			});

			if Consumes {
				let To = Owner_Label(Other);

				if From != To {
					Targets.insert(To);
				}
			}
		}

		for To in Targets {
			Push(&mut Map, &From, &To, &format!("producer {}", Entry.ID));
		}
	}

	Edges(Map)
}

/// Transitive shard invalidation from the changed shard seeds: the ordered
/// impacted shards and the triggered cross-shard edges.
pub fn Shard_Invalidation_Of(
	Impact_Graph: &Graph::Graph,

	Seeds: &[String],
) -> (Vec<String>, Vec<Edge>) {
	let Dependencies = Shard_Dependencies_Of(Impact_Graph);

	let mut Visited: BBTreeSet<String> =
		Seeds.iter().cloned().filter(|Each| !Each.is_empty()).collect();

	loop {
		let mut Added = false;

		for Each in &Dependencies {
			if Visited.contains(&Each.From) && Visited.insert(Each.To.clone()) {
				Added = true;
			}
		}

		if !Added {
			break;
		}
	}

	let Ordered = crate::Validate::Impact::Shards::Ordered(
		&Visited.iter().cloned().collect::<Vec<_>>(),
	);

	let Edges = Dependencies
		.into_iter()
		.filter(|Each| {
			Visited.contains(&Each.From) && Visited.contains(&Each.To)
		})
		.collect();

	(Ordered, Edges)
}

/// Transitive owner invalidation from the changed owner seeds: the ordered
/// impacted owners and the triggered cross-owner edges.
pub fn Owner_Invalidation_Of(
	Impact_Graph: &Graph::Graph,

	Seeds: &[String],
) -> (Vec<String>, Vec<Edge>) {
	let Dependencies = Owner_Dependencies_Of(Impact_Graph);

	let mut Visited: BBTreeSet<String> =
		Seeds.iter().cloned().filter(|Each| !Each.is_empty()).collect();

	loop {
		let mut Added = false;

		for Each in &Dependencies {
			if Visited.contains(&Each.From) && Visited.insert(Each.To.clone()) {
				Added = true;
			}
		}

		if !Added {
			break;
		}
	}

	let Ordered = Ordered_Owners(&Visited);

	let Edges = Dependencies
		.into_iter()
		.filter(|Each| {
			Visited.contains(&Each.From) && Visited.contains(&Each.To)
		})
		.collect();

	(Ordered, Edges)
}

/// Invalidate the shared collector scan cache for changed root-relative paths
/// through `Hosted::Scan::Cache::Invalidate_Path` (the changed file and its
/// parent directory record); returns the evicted record count. Cross-owner
/// invalidation reuses the one Hosted::Scan cache owner, never a parallel map.
pub fn Invalidate_Scan_Cache(
	Root: &std::path::Path,

	Changed: &[String],
) -> usize {
	let mut Removed = 0usize;

	for File in Changed {
		let Normal = crate::Validate::Select::Normalize(File);

		if Normal.is_empty() {
			continue;
		}

		let At = Root.join(&Normal);

		Removed += Hosted::Scan::Cache::Invalidate_Path(&At);

		if let Some(Parent) = At.parent() {
			if Parent != Root {
				Removed += Hosted::Scan::Cache::Invalidate_Path(Parent);
			}
		}
	}

	Removed
}

fn Selector_Shards(Selectors: &[&str]) -> BBTreeSet<String> {
	let mut Found: Vec<String> = Vec::new();

	for Selector in Selectors {
		Found.extend(crate::Validate::Shard::Of_Section(Selector));

		for Family in Rest::Fact::Family::Of_Section(Selector) {
			for Section in Family.Sections {
				Found.extend(crate::Validate::Shard::Of_Section(Section));
			}
		}

		for Family in Rest::Fact::Family::Of(Selector) {
			for Section in Family.Sections {
				Found.extend(crate::Validate::Shard::Of_Section(Section));
			}
		}
	}

	crate::Validate::Impact::Shards::Ordered(&Found).into_iter().collect()
}

fn Push(
	Map: &mut BBTreeMap<(String, String), BBTreeSet<String>>,

	From: &str,

	To: &str,

	Via: &str,
) {
	if From.is_empty() || To.is_empty() || From == To {
		return;
	}

	Map.entry((From.to_string(), To.to_string()))
		.or_default()
		.insert(Via.to_string());
}

fn Edges(Map: BBTreeMap<(String, String), BBTreeSet<String>>) -> Vec<Edge> {
	let mut Out: Vec<Edge> = Vec::new();

	for ((From, To), Vias) in Map {
		let Via = Vias.into_iter().collect::<Vec<_>>().join(", ");

		Out.push(Edge { From, To, Via });
	}

	Out
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Validate::Impact::Graph;
