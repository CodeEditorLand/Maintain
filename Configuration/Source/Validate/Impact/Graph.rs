//! # Validate::Impact::Graph: the typed incremental impact graph rows
//!
//! ## Contract
//!
//! - `Row`: one typed directed edge `From_Kind:From --Relation--> To_Kind:To`
//!   over the closed `Node_Kind` and `Relation` vocabularies.
//! - `Graph::Build()`: derives every row from the existing owners only:
//!   `::GeneratorRegistry::Owner::Owners::Fn`, `Generator::Generators::Fn`,
//!   `Derivation::Derivations::Fn`, `Artifact::Other_Artifacts::Fn`
//!   (owner -> producer, producer -> artifact, artifact -> consuming producer,
//!   producer -> gate/validator, ledger output -> declared validator/gate
//!   inputs), `Rest::Fact::Family::Families` (fact family -> producer or
//!   validator/gate that reads or writes one of its sections, and family
//!   outputs), `crate::Registry::Validators::Fn` and
//!   `crate::Registry::Derivation::Gates::Fn`, `crate::Gate::Checks`,
//!   `::VerificationMatrix::Registry::{Rows, Gate_Inputs}` (validator/gate ->
//!   matrix row -> unit/vitest test, scenario and probe). No second table or
//!   hand-maintained edge list exists.
//! - `Graph::Targets` / `Graph::Sources`: deterministic adjacency lookup in
//!   `Row` order; `Graph::From_Rows` rebuilds a graph from persisted rows.
//! - Pattern matching uses the one `Validate::Select` matcher (`Path_Matches`,
//!   `Source_Matches`, `Input_Matches`, `Output_Matches`, `Selector_Matches`),
//!   so the graph and the selection owner agree.
//! - `MUST NOT` read or write files; `Build` is pure metadata classification.
//!
//! ## Limits
//!
//! - File-to-row mapping for source files stays with `Validate::Select`
//!   (`Row_Source_Matches`, matrix anchors, scenario definitions); the graph
//!   carries the metadata relations above and the fact-family source patterns
//!   live in `Rest::Fact::Family`.
//! - A cycle in the metadata (two producers consuming each other's outputs) is
//!   a legal graph; closure walks keep a visited set and terminate.

/// Schema tag of the persisted impact graph rows.
pub const Schema: &str = "Land.ImpactGraph/1";

/// The kind of one graph node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Node_Kind {
	/// A `Registry::Owners` owner.
	Owner,

	/// A `Rest::Fact::Family` fact family.
	Fact_Family,

	/// One declared generator/derivation output selector.
	Artifact,

	/// One generation-ledger row (generator, derivation or other artifact).
	Producer,

	/// One registered static validator.
	Validator,

	/// One named gate (`Gate::Checks`, derivation gate or matrix gate input).
	Gate,

	/// One verification-matrix row.
	Row,

	/// One Rust unit-test anchor (`<path>#<name>`).
	Unit_Test,

	/// One vitest anchor (`<path>#<title>`).
	Vitest_Test,

	/// One built-in scenario id.
	Scenario,

	/// One packaged probe (`<scenario>#<token>`).
	Probe,
}

impl Node_Kind {
	/// The stable wire spelling.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Owner => "owner",

			Self::Fact_Family => "fact-family",

			Self::Artifact => "artifact",

			Self::Producer => "producer",

			Self::Validator => "validator",

			Self::Gate => "gate",

			Self::Row => "row",

			Self::Unit_Test => "unit-test",

			Self::Vitest_Test => "vitest-test",

			Self::Scenario => "scenario",

			Self::Probe => "probe",
		}
	}

	/// The compact binary tag of this node kind.
	pub fn Code(&self) -> u8 {
		match self {
			Self::Owner => 1,

			Self::Fact_Family => 2,

			Self::Artifact => 3,

			Self::Producer => 4,

			Self::Validator => 5,

			Self::Gate => 6,

			Self::Row => 7,

			Self::Unit_Test => 8,

			Self::Vitest_Test => 9,

			Self::Scenario => 10,

			Self::Probe => 11,
		}
	}

	/// Resolve one compact binary tag.
	pub fn Of_Code(Code: u8) -> Option<Self> {
		match Code {
			1 => Some(Self::Owner),

			2 => Some(Self::Fact_Family),

			3 => Some(Self::Artifact),

			4 => Some(Self::Producer),

			5 => Some(Self::Validator),

			6 => Some(Self::Gate),

			7 => Some(Self::Row),

			8 => Some(Self::Unit_Test),

			9 => Some(Self::Vitest_Test),

			10 => Some(Self::Scenario),

			11 => Some(Self::Probe),

			_ => None,
		}
	}
}

/// The relation one graph row carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Relation {
	/// Owner -> Producer.
	Owns,

	/// Fact family -> Producer, Validator or Gate that reads or writes it.
	Feeds,

	/// Producer -> Artifact.
	Produces,

	/// Artifact -> consuming Producer.
	Consumes,

	/// Producer -> Validator or Gate.
	Gates,

	/// Validator or Gate -> matrix Row.
	Verifies,

	/// Row -> Unit_Test, Vitest_Test, Scenario or Probe.
	Tests,
}

impl Relation {
	/// The stable wire spelling.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Owns => "owns",

			Self::Feeds => "feeds",

			Self::Produces => "produces",

			Self::Consumes => "consumes",

			Self::Gates => "gates",

			Self::Verifies => "verifies",

			Self::Tests => "tests",
		}
	}

	/// The compact binary tag of this relation.
	pub fn Code(&self) -> u8 {
		match self {
			Self::Owns => 1,

			Self::Feeds => 2,

			Self::Produces => 3,

			Self::Consumes => 4,

			Self::Gates => 5,

			Self::Verifies => 6,

			Self::Tests => 7,
		}
	}

	/// Resolve one compact binary tag.
	pub fn Of_Code(Code: u8) -> Option<Self> {
		match Code {
			1 => Some(Self::Owns),

			2 => Some(Self::Feeds),

			3 => Some(Self::Produces),

			4 => Some(Self::Consumes),

			5 => Some(Self::Gates),

			6 => Some(Self::Verifies),

			7 => Some(Self::Tests),

			_ => None,
		}
	}
}

/// One typed impact-graph edge row.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Row {
	/// Kind of the source node.
	pub From_Kind: Node_Kind,

	/// Key of the source node.
	pub From: String,

	/// Relation from source to destination.
	pub Relation: Relation,

	/// Kind of the destination node.
	pub To_Kind: Node_Kind,

	/// Key of the destination node.
	pub To: String,
}

/// The compact typed impact graph: one sorted set of edge rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
	Rows: BBTreeSet<Row>,
}

impl Graph {
	/// Start an empty graph.
	pub fn New() -> Self { Graph { Rows: BBTreeSet::new() } }

	/// Rebuild a graph from persisted rows.
	pub fn From_Rows(Rows: impl IntoIterator<Item = Row>) -> Self {
		let mut Out = Graph::New();

		for Each in Rows {
			Out.Rows.insert(Each);
		}

		Out
	}

	/// Every row in deterministic `Row` order.
	pub fn Rows(&self) -> &BBTreeSet<Row> { &self.Rows }

	/// Number of rows.
	pub fn Len(&self) -> usize { self.Rows.len() }

	/// Add one edge row; returns whether it was new.
	pub fn Add(
		&mut self,

		From_Kind: Node_Kind,

		From: &str,

		Relation: Relation,

		To_Kind: Node_Kind,

		To: &str,
	) -> bool {
		self.Rows.insert(Row {
			From_Kind,

			From: From.to_string(),

			Relation,

			To_Kind,

			To: To.to_string(),
		})
	}

	/// Destination keys of one outgoing relation, in row order.
	pub fn Targets(
		&self,

		From_Kind: Node_Kind,

		From: &str,

		Relation: Relation,

		To_Kind: Node_Kind,
	) -> Vec<String> {
		self.Rows
			.iter()
			.filter(|Each| {
				Each.From_Kind == From_Kind
					&& Each.From.as_str() == From
					&& Each.Relation == Relation
					&& Each.To_Kind == To_Kind
			})
			.map(|Each| Each.To.clone())
			.collect()
	}

	/// Source keys of one incoming relation, in row order.
	pub fn Sources(
		&self,

		To_Kind: Node_Kind,

		To: &str,

		Relation: Relation,

		From_Kind: Node_Kind,
	) -> Vec<String> {
		self.Rows
			.iter()
			.filter(|Each| {
				Each.To_Kind == To_Kind
					&& Each.To.as_str() == To
					&& Each.Relation == Relation
					&& Each.From_Kind == From_Kind
			})
			.map(|Each| Each.From.clone())
			.collect()
	}

	/// Producers reachable from `Seeds` through `Produces` and `Consumes`
	/// edges (the producer/artifact closure), sorted; a visited set keeps a
	/// cyclic metadata graph finite.
	pub fn Producer_Closure(&self, Seeds: &[String]) -> Vec<String> {
		let mut Visited: BBTreeSet<String> = Seeds.iter().cloned().collect();

		loop {
			let Current: Vec<String> = Visited.iter().cloned().collect();

			let mut Added = false;

			for ID in &Current {
				for Artifact in self.Targets(
					Node_Kind::Producer,
					ID,
					Relation::Produces,
					Node_Kind::Artifact,
				) {
					for Consumer in self.Targets(
						Node_Kind::Artifact,
						&Artifact,
						Relation::Consumes,
						Node_Kind::Producer,
					) {
						if Visited.insert(Consumer) {
							Added = true;
						}
					}
				}
			}

			if !Added {
				break;
			}
		}

		Visited.into_iter().collect()
	}

	/// Build the graph from the existing registry, fact-family and matrix
	/// owners only.
	///
	/// # Errors
	///
	/// Returns a message when a metadata owner cannot be read; the current
	/// owners are static tables and never fail.
	pub fn Build() -> Result<Self, String> {
		let mut Out = Graph::New();

		let Entries = Entries();

		let Owners = ::GeneratorRegistry::Owner::Owners::Fn();

		let Families = Rest::Fact::Family::Families();

		let Declared = Declarations();

		for Owner in Owners {
			for Entry in &Entries {
				if Entry.Owner == Owner.Name
					|| crate::Validate::Select::Path_Matches(
						Entry.Source,
						Owner.Root,
					) {
					Out.Add(
						Node_Kind::Owner,
						Owner.Name,
						Relation::Owns,
						Node_Kind::Producer,
						Entry.ID,
					);
				}
			}
		}

		for Entry in &Entries {
			for Output in Entry.Outputs {
				Out.Add(
					Node_Kind::Producer,
					Entry.ID,
					Relation::Produces,
					Node_Kind::Artifact,
					Output,
				);
			}

			if !Entry.Gate.is_empty() {
				let (Kind, Name) = Gate_Node(Entry.Gate);

				Out.Add(
					Node_Kind::Producer,
					Entry.ID,
					Relation::Gates,
					Kind,
					Name,
				);
			}

			for Other in &Entries {
				if Other.ID == Entry.ID {
					continue;
				}

				for Output in Entry.Outputs {
					if Other.Inputs.iter().any(|Input| {
						crate::Validate::Select::Selector_Matches(Output, Input)
					}) {
						Out.Add(
							Node_Kind::Artifact,
							Output,
							Relation::Consumes,
							Node_Kind::Producer,
							Other.ID,
						);
					}
				}
			}

			for Declaration in &Declared {
				if Declaration_Matches_Entry(Declaration.Input, Entry) {
					let (Kind, Name) = Declaration_Node(Declaration);

					Out.Add(
						Node_Kind::Producer,
						Entry.ID,
						Relation::Gates,
						Kind,
						Name,
					);
				}
			}
		}

		for Family in Families {
			for Section in Family.Sections {
				for Entry in &Entries {
					let Reads = Entry
						.Inputs
						.iter()
						.any(|Input| Section_Matches(Input, Section));

					let Writes = Entry
						.Outputs
						.iter()
						.any(|Output| Section_Matches(Output, Section));

					if Reads || Writes {
						Out.Add(
							Node_Kind::Fact_Family,
							Family.Name,
							Relation::Feeds,
							Node_Kind::Producer,
							Entry.ID,
						);
					}
				}

				for Declaration in &Declared {
					if Declaration.Input.Kind
						== ::GeneratorRegistry::Input::Input_Kind::Enum::Digest
						&& Section_Matches(Declaration.Input.Value, Section)
					{
						let (Kind, Name) = Declaration_Node(Declaration);

						Out.Add(
							Node_Kind::Fact_Family,
							Family.Name,
							Relation::Feeds,
							Kind,
							Name,
						);
					}
				}
			}

			for Output in Family.Outputs {
				for Entry in &Entries {
					let Reads = Entry.Inputs.iter().any(|Input| {
						crate::Validate::Select::Output_Matches(Output, Input)
							|| crate::Validate::Select::Selector_Matches(
								Output, Input,
							)
					});

					let Writes = Entry.Outputs.iter().any(|Each| {
						crate::Validate::Select::Selector_Matches(Each, Output)
					});

					if Reads || Writes {
						Out.Add(
							Node_Kind::Fact_Family,
							Family.Name,
							Relation::Feeds,
							Node_Kind::Producer,
							Entry.ID,
						);
					}
				}
			}
		}

		for Matrix in ::VerificationMatrix::Registry::Rows() {
			for Gate in Matrix.Structural_Gates {
				let (Kind, Name) = match Gate.Kind {
					::VerificationMatrix::Model::Gate_Kind::Validator => {
						(Node_Kind::Validator, Gate.Name)
					},

					::VerificationMatrix::Model::Gate_Kind::Gate => {
						(Node_Kind::Gate, Gate.Name)
					},
				};

				Out.Add(
					Kind,
					Name,
					Relation::Verifies,
					Node_Kind::Row,
					Matrix.ID,
				);
			}

			for Test in Matrix.Unit_Tests {
				Out.Add(
					Node_Kind::Row,
					Matrix.ID,
					Relation::Tests,
					Node_Kind::Unit_Test,
					&format!("{}#{}", Test.Path, Test.Name),
				);
			}

			for Test in Matrix.Vitest_Tests {
				Out.Add(
					Node_Kind::Row,
					Matrix.ID,
					Relation::Tests,
					Node_Kind::Vitest_Test,
					&format!("{}#{}", Test.Path, Test.Name),
				);
			}

			for Control in Matrix.Negative_Controls {
				Add_Control(&mut Out, Matrix.ID, Control);
			}

			for Probe in Matrix.Packaged_Probes {
				let Probe_Key = format!("{}#{}", Probe.Scenario, Probe.Token);

				Out.Add(
					Node_Kind::Row,
					Matrix.ID,
					Relation::Tests,
					Node_Kind::Scenario,
					Probe.Scenario,
				);

				Out.Add(
					Node_Kind::Row,
					Matrix.ID,
					Relation::Tests,
					Node_Kind::Probe,
					&Probe_Key,
				);

				Out.Add(
					Node_Kind::Scenario,
					Probe.Scenario,
					Relation::Tests,
					Node_Kind::Probe,
					&Probe_Key,
				);

				for Control in Probe.Negative_Controls {
					Add_Control(&mut Out, Matrix.ID, Control);
				}
			}
		}

		Ok(Out)
	}
}

fn Add_Control(
	Graph: &mut Graph,

	Row_ID: &str,

	Control: &::VerificationMatrix::Model::Negative_Control,
) {
	match Control.Kind {
		::VerificationMatrix::Model::Control_Kind::Scenario => {
			Graph.Add(
				Node_Kind::Row,
				Row_ID,
				Relation::Tests,
				Node_Kind::Scenario,
				Control.Reference,
			);
		},

		::VerificationMatrix::Model::Control_Kind::Unit_Test => {
			Graph.Add(
				Node_Kind::Row,
				Row_ID,
				Relation::Tests,
				Node_Kind::Unit_Test,
				Control.Reference,
			);
		},

		::VerificationMatrix::Model::Control_Kind::Vitest_Test => {
			Graph.Add(
				Node_Kind::Row,
				Row_ID,
				Relation::Tests,
				Node_Kind::Vitest_Test,
				Control.Reference,
			);
		},
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Entry_Kind {
	Generator,

	Derivation,

	Artifact,
}

#[derive(Clone, Copy)]
pub(crate) struct Entry {
	pub(crate) Kind: Entry_Kind,

	pub(crate) ID: &'static str,

	pub(crate) Alias: &'static str,

	pub(crate) Owner: &'static str,

	pub(crate) Source: &'static str,

	pub(crate) Inputs: &'static [&'static str],

	pub(crate) Outputs: &'static [&'static str],

	pub(crate) Gate: &'static str,
}

pub(crate) fn Entries() -> Vec<Entry> {
	let mut Out: Vec<Entry> = Vec::new();

	for Each in ::GeneratorRegistry::Generator::Generators::Fn() {
		Out.push(Entry {
			Kind: Entry_Kind::Generator,

			ID: Each.ID,

			Alias: "",

			Owner: Each.Owner,

			Source: Each.Source,

			Inputs: Each.Inputs,

			Outputs: Each.Outputs,

			Gate: Each.Gate,
		});
	}

	for Each in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		Out.push(Entry {
			Kind: Entry_Kind::Derivation,

			ID: Each.Ledger.ID,

			Alias: Each.ID,

			Owner: Each.Ledger.Domain,

			Source: Each.Ledger.Source,

			Inputs: Each.Ledger.Inputs,

			Outputs: Each.Ledger.Outputs,

			Gate: Each.Ledger.Gate,
		});
	}

	for Each in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		Out.push(Entry {
			Kind: Entry_Kind::Artifact,

			ID: Each.Ledger.ID,

			Alias: "",

			Owner: Each.Ledger.Domain,

			Source: Each.Ledger.Source,

			Inputs: Each.Ledger.Inputs,

			Outputs: Each.Ledger.Outputs,

			Gate: Each.Ledger.Gate,
		});
	}

	Out
}

#[derive(Clone, Copy)]
pub(crate) struct Declared {
	pub(crate) Is_Validator: bool,

	pub(crate) Name: &'static str,

	pub(crate) Input: &'static ::GeneratorRegistry::Input::Input_Declaration::Struct,
}

pub(crate) fn Declarations() -> Vec<Declared> {
	let mut Out: Vec<Declared> = Vec::new();

	for Validator in crate::Registry::Validators::Fn() {
		for Input in Validator.Inputs {
			Out.push(Declared {
				Is_Validator: true,

				Name: Validator.Name,

				Input,
			});
		}
	}

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		for Input in Gate.Inputs {
			Out.push(Declared { Is_Validator: false, Name: Gate.Name, Input });
		}
	}

	for Gate in ::VerificationMatrix::Registry::Gate_Inputs() {
		for Input in Gate.Inputs {
			Out.push(Declared { Is_Validator: false, Name: Gate.Name, Input });
		}
	}

	for Check in crate::Gate::Checks::All() {
		for Input in crate::Gate::Checks::Inputs(Check.Name) {
			Out.push(Declared { Is_Validator: false, Name: Check.Name, Input });
		}
	}

	Out
}

fn Declaration_Node(Declaration: &Declared) -> (Node_Kind, &'static str) {
	match Declaration.Is_Validator {
		true => (Node_Kind::Validator, Declaration.Name),

		false => (Node_Kind::Gate, Declaration.Name),
	}
}

fn Gate_Node(Name: &'static str) -> (Node_Kind, &'static str) {
	match crate::Registry::Validators::Fn().iter().any(|Each| Each.Name == Name)
	{
		true => (Node_Kind::Validator, Name),

		false => (Node_Kind::Gate, Name),
	}
}

fn Declaration_Matches_Entry(
	Input: &::GeneratorRegistry::Input::Input_Declaration::Struct,

	Entry: &Entry,
) -> bool {
	match Input.Kind {
		::GeneratorRegistry::Input::Input_Kind::Enum::File => {
			crate::Validate::Select::Input_Matches(Input.Value, Entry.Source)
				|| crate::Validate::Select::Source_Matches(
					Input.Value,
					Entry.Source,
				)
				|| Entry.Inputs.iter().any(|Each| {
					crate::Validate::Select::Input_Matches(Input.Value, Each)
						|| crate::Validate::Select::Input_Matches(
							Each,
							Input.Value,
						)
				})
				|| Entry.Outputs.iter().any(|Each| {
					crate::Validate::Select::Output_Matches(Each, Input.Value)
				})
		},

		::GeneratorRegistry::Input::Input_Kind::Enum::Owner => {
			Entry.Owner == Input.Value
				|| ::GeneratorRegistry::Owner::Owners::Fn()
					.iter()
					.find(|Each| Each.Name == Input.Value)
					.map(|Each| {
						crate::Validate::Select::Path_Matches(
							Entry.Source,
							Each.Root,
						) || crate::Validate::Select::Source_Matches(
							Entry.Source,
							Each.Root,
						)
					})
					.unwrap_or(false)
		},

		::GeneratorRegistry::Input::Input_Kind::Enum::Digest => {
			Entry.Inputs.iter().chain(Entry.Outputs.iter()).any(|Each| {
				crate::Validate::Select::Selector_Matches(Each, Input.Value)
					|| crate::Validate::Select::Selector_Matches(
						Input.Value,
						Each,
					)
			})
		},
	}
}

/// Whether a generator/ledger input selector names one fact-family section.
pub fn Section_Matches(Input: &str, Section: &str) -> bool {
	let Some(Rest) = Common::Profile::Layout::Build::StoreFile::Strip_Selector(Input.trim())
	else {
		return false;
	};

	let Declared = Rest.split('#').next().unwrap_or("").trim();

	Declared == Section
		|| Declared
			.strip_prefix(Section)
			.is_some_and(|Tail| Tail.starts_with('.') || Tail.starts_with('/'))
}

use bbtree::unsync::BBTreeSet;
