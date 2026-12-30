//! # DeriveTransport::Transport::Project::SurfaceGraph: universal Graph edges and descriptor-driven consumer projections
//!
//! ## Contract
//!
//! - `Edges(Rows) -> Vec<EdgeRow>` emits one typed universal Graph edge per
//!   descriptor relation field for every `SurfaceDescriptor` row: `Owns`
//!   (Owner), `Encodes` (Codec), `Routes` (Kind/Shape router identity), `Guards`
//!   (Guard), `Verifies` (Tests + Certificate), `Projects` (Family),
//!   `Implements` (Implementation kind), `Profiles` (Tier + Capability),
//!   `Measures` (Family + Weight), `Derives` (Source) and `Versions`
//!   (Provenance); relation labels come from the closed
//!   `Common::Surface::Graph::RelationKind` family, never a hand table.
//! - `Validate(Rows, Edges)` validates the rows through `Closure::Conform::Rows`,
//!   builds the closure graph through `Closure::Graph::Build` and evaluates it
//!   through `Closure::Graph::Evaluate` (the universal `Graph::Validate`/
//!   `Evaluate` path), then refuses any missing, extra or duplicate edge so the
//!   generated edges equal the derived graph 1:1.
//! - `Derived_Rows(Edges, Digest)` publishes one `RowKind = "Edge"` row per
//!   edge and one `GraphSummary` row into `Store::Derived::Kind::SurfaceDescriptor`
//!   (no second derived kind).
//! - `RenderRust(Edges)` / `RenderTs(Edges)` emit the typed edge constants, the
//!   typed per-relation `Common::Surface::Graph::Edge<R>` accessors, the graph
//!   evaluator and the consumer-facing generic OwnerGate/Router/Codec/
//!   EffectLedger lookups (`Row_Of`, `Owner_Of`, `Codec_Of`, `Route_Of`,
//!   `Effect_Policy_Of`, `Owner_Gate`, `Admit_Owner`; TS `SurfaceRowOf`,
//!   `SurfaceOwnerOf`, `SurfaceCodecOf`, `SurfaceRouteOf`,
//!   `SurfaceEffectPolicyOf`, `SurfaceAdmitOwner`).
//! - Version-agnostic provenance travels on the `Versions` edge (`Provenance`);
//!   profile-parameterized policy travels on the `Profiles` edges (`Tier` and
//!   `Capability`).
//!
//! ## Limits
//!
//! - Pure projection over the derived rows; the caller (`CodegenTransport`)
//!   validates before emission and publishes after a real write.

/// One derived universal Graph edge row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeRow {
	/// Closed relation label (`Owns`, `Encodes`, ...).
	pub Relation: &'static str,

	/// Source descriptor row address.
	pub From: String,

	/// Typed relation target node identity.
	pub To: String,

	/// Relation label (owner, codec, router identity, guard, test, certificate, ...).
	pub Label: String,
}

/// Emits the typed universal Graph edges for every descriptor row.
pub fn Edges(Rows: &[Descriptor::Struct]) -> Vec<EdgeRow> {
	let mut Out: Vec<EdgeRow> = Vec::with_capacity(Rows.len() * 12);

	for Row in Rows {
		let From = Row.ID.clone();

		let Route = format!("{}/{}", Row.Kind.As_Str(), Row.Shape);

		Out.push(EdgeRow {
			Relation: RelationKind::Enum::Owns.As_Str(),
			From: From.clone(),
			To: format!("Owner/{}", Row.Owner),
			Label: Row.Owner.clone(),
		});

		Out.push(EdgeRow {
			Relation: RelationKind::Enum::Encodes.As_Str(),
			From: From.clone(),
			To: format!("Codec/{}", Row.Codec),
			Label: Row.Codec.clone(),
		});

		Out.push(EdgeRow {
			Relation: RelationKind::Enum::Routes.As_Str(),
			From: From.clone(),
			To: format!("Route/{Route}"),
			Label: Route,
		});

		Out.push(EdgeRow {
			Relation: RelationKind::Enum::Guards.As_Str(),
			From: From.clone(),
			To: format!("Guard/{}", Row.Guard),
			Label: Row.Guard.clone(),
		});

		Out.push(EdgeRow {
			Relation: RelationKind::Enum::Verifies.As_Str(),
			From: From.clone(),
			To: format!("Test/{}", Row.Tests),
			Label: Row.Tests.clone(),
		});

		Out.push(EdgeRow {
			Relation: RelationKind::Enum::Verifies.As_Str(),
			From: From.clone(),
			To: format!("Certificate/{}", Row.Certificate),
			Label: Row.Certificate.clone(),
		});

		Out.push(EdgeRow {
			Relation: RelationKind::Enum::Projects.As_Str(),
			From: From.clone(),
			To: format!("Projection/{}", Row.Family),
			Label: Row.Family.clone(),
		});

		Out.push(EdgeRow {
			Relation: RelationKind::Enum::Implements.As_Str(),
			From: From.clone(),
			To: format!("Implementation/{}", Row.Implementation.As_Str()),
			Label: Row.Implementation.As_Str().to_string(),
		});

		Out.push(EdgeRow {
			Relation: RelationKind::Enum::Derives.As_Str(),
			From: From.clone(),
			To: format!("Source/{}", Row.Source),
			Label: Row.Source.clone(),
		});

		if !Row.Tier.trim().is_empty() {
			Out.push(EdgeRow {
				Relation: RelationKind::Enum::Profiles.As_Str(),
				From: From.clone(),
				To: format!("Tier/{}", Row.Tier),
				Label: Row.Tier.clone(),
			});
		}

		if !Row.Capability.trim().is_empty() {
			Out.push(EdgeRow {
				Relation: RelationKind::Enum::Profiles.As_Str(),
				From: From.clone(),
				To: format!("Capability/{}", Row.Capability),
				Label: Row.Capability.clone(),
			});
		}

		Out.push(EdgeRow {
			Relation: RelationKind::Enum::Versions.As_Str(),
			From: From.clone(),
			To: format!("Version/{}", Row.Provenance),
			Label: Row.Provenance.clone(),
		});

		Out.push(EdgeRow {
			Relation: RelationKind::Enum::Measures.As_Str(),
			From: From.clone(),
			To: format!("Family/{}", Row.Family),
			Label: Row.Family.clone(),
		});

		Out.push(EdgeRow {
			Relation: RelationKind::Enum::Measures.As_Str(),
			From: From.clone(),
			To: format!("Weight/{}", Row.Weight),
			Label: Row.Weight.to_string(),
		});
	}

	Out
}

/// Validates rows and generated edges through the universal graph evaluator and
/// requires the generated edges to equal the derived graph 1:1.
pub fn Validate(Rows: &[Descriptor::Struct], Edges: &[EdgeRow]) -> Result<(), String> {
	Common::Surface::Closure::Conform::Rows(Rows)?;

	let Closure = ClosureGraph::Build(Rows)?;

	let _Measured = ClosureGraph::Evaluate(&Closure)?;

	let mut Expected: BTreeSet<(String, String, String, String)> = BTreeSet::new();

	Collect_Expected(&mut Expected, &Closure.Owns);

	Collect_Expected(&mut Expected, &Closure.Encodes);

	Collect_Expected(&mut Expected, &Closure.Routes);

	Collect_Expected(&mut Expected, &Closure.Guards);

	Collect_Expected(&mut Expected, &Closure.Verifies);

	Collect_Expected(&mut Expected, &Closure.Implements);

	Collect_Expected(&mut Expected, &Closure.Projects);

	Collect_Expected(&mut Expected, &Closure.Derives);

	Collect_Expected(&mut Expected, &Closure.Profiles);

	Collect_Expected(&mut Expected, &Closure.Versions);

	Collect_Expected(&mut Expected, &Closure.Measures);

	let Surface_Ids: BTreeSet<&str> = Rows.iter().map(|Row| Row.ID.as_str()).collect();

	let mut Actual: BTreeSet<(String, String, String, String)> = BTreeSet::new();

	for Each in Edges {
		if !RelationKind::ALL
			.iter()
			.any(|Known| Known.As_Str() == Each.Relation)
		{
			return Err(format!(
				"surface-graph: edge `{}` -> `{}` has unknown relation `{}`",
				Each.From, Each.To, Each.Relation
			));
		}

		if Each.From.trim().is_empty()
			|| Each.To.trim().is_empty()
			|| Each.Label.trim().is_empty()
		{
			return Err(format!(
				"surface-graph: edge `{}` -> `{}` has an empty endpoint or label",
				Each.From, Each.To
			));
		}

		if !Surface_Ids.contains(Each.From.as_str()) {
			return Err(format!(
				"surface-graph: edge `{}` -> `{}` has no descriptor row source",
				Each.From, Each.To
			));
		}

		if !Actual.insert((
			Each.Relation.to_string(),
			Each.From.clone(),
			Each.To.clone(),
			Each.Label.clone(),
		)) {
			return Err(format!(
				"surface-graph: duplicate edge `{}` -> `{}` ({})",
				Each.From, Each.To, Each.Relation
			));
		}
	}

	if let Some(Missing) = Expected.difference(&Actual).next() {
		return Err(format!(
			"surface-graph: missing edge `{}`: {} -> {} (label `{}`)",
			Missing.0, Missing.1, Missing.2, Missing.3
		));
	}

	if let Some(Extra) = Actual.difference(&Expected).next() {
		return Err(format!(
			"surface-graph: unexpected edge `{}`: {} -> {} (label `{}`)",
			Extra.0, Extra.1, Extra.2, Extra.3
		));
	}

	Ok(())
}

fn Collect_Expected<R: Common::Surface::Graph::Relation>(
	Out: &mut BTreeSet<(String, String, String, String)>,
	Edges: &[Common::Surface::Graph::Edge<R>],
) {
	for Each in Edges {
		Out.insert((
			Each.Relation.As_Str().to_string(),
			Each.From.clone(),
			Each.To.clone(),
			Each.Label.clone(),
		));
	}
}

/// Projects generated edges to `Store::Derived::Kind::SurfaceDescriptor` rows
/// (`RowKind = "Edge"`) plus one `GraphSummary` row.
pub fn Derived_Rows(Edges: &[EdgeRow], Source_Digest: &str) -> Vec<Store::Derived::Row::Type> {
	let Provenance = "Maintain.Codegen.Transport@SurfaceGraph/1";

	let mut Out: Vec<Store::Derived::Row::Type> = Vec::with_capacity(Edges.len() + 1);

	for Each in Edges {
		let Key = format!("Edge/{}:{}->{}", Each.Relation, Each.From, Each.To);

		let Values = vec![
			Text_Column("Certificate", "Land.SurfaceDescriptor/1"),
			Text_Column("ID", &Key),
			Text_Column("Kind", Each.Relation),
			Text_Column("Member", &Each.To),
			Text_Column("Provenance", Provenance),
			Text_Column("RowKind", "Edge"),
			Text_Column("Shape", &Each.From),
			Text_Column("Source", &Each.Label),
			Text_Column("Tests", "Element/Maintain/Test/Codegen/TransportManifest"),
			Unsigned_Column("Weight", 1),
		];

		Out.push(Store::Derived::Row::Type {
			Kind: Store::Derived::Kind::Enum::SurfaceDescriptor,
			Key,
			Values,
			Provenance: Provenance.to_string(),
			Source_Digest: Source_Digest.to_string(),
		});
	}

	Out.push(Store::Derived::Row::Type {
		Kind: Store::Derived::Kind::Enum::SurfaceDescriptor,
		Key: String::from("GraphSummary"),
		Values: vec![
			Text_Column("ID", "GraphSummary"),
			Text_Column("Provenance", Provenance),
			Text_Column("RowKind", "GraphSummary"),
			Unsigned_Column("Total", Edges.len() as u64),
			Unsigned_Column("Weight", Edges.len() as u64),
		],
		Provenance: Provenance.to_string(),
		Source_Digest: Source_Digest.to_string(),
	});

	Out
}

fn Text_Column(Name: &str, Value: &str) -> Store::Derived::Column::Type {
	Store::Derived::Column::Type {
		Name: Name.to_string(),
		Value: Store::Derived::Value::Enum::Text(Value.to_string()),
	}
}

fn Unsigned_Column(Name: &str, Value: u64) -> Store::Derived::Column::Type {
	Store::Derived::Column::Type {
		Name: Name.to_string(),
		Value: Store::Derived::Value::Enum::Unsigned(Value),
	}
}

fn Rust_String(Text: &str) -> String { format!("{:?}", Text) }

fn TS_String(Text: &str) -> String {
	let mut Out = String::from("\"");

	for Character in Text.chars() {
		match Character {
			'\\' => Out.push_str("\\\\"),
			'"' => Out.push_str("\\\""),
			'\n' => Out.push_str("\\n"),
			'\r' => Out.push_str("\\r"),
			'\t' => Out.push_str("\\t"),
			_ => Out.push(Character),
		}
	}

	Out.push('"');

	Out
}

/// Renders the Rust universal Graph edge projection, evaluator and consumer lookups.
pub fn RenderRust(Edges: &[EdgeRow]) -> String {
	let mut Out = String::new();

	Out.push_str("\n/// Number of generated universal Graph edges.\n");

	Out.push_str(&format!(
		"pub const GRAPH_EDGE_COUNT:usize = {}usize;\n\n",
		Edges.len()
	));

	Out.push_str("/// One generated universal Graph edge row (descriptor row -> typed relation target).\n");

	Out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n");

	Out.push_str("pub struct GraphEdgeRow {\n\tpub From:&'static str,\n\tpub To:&'static str,\n\tpub Relation:&'static str,\n\tpub Label:&'static str,\n}\n\n");

	Out.push_str("/// Every generated universal Graph edge: Owns/Encodes/Routes/Guards/Verifies/Projects/Implements/Profiles/Measures/Derives/Versions.\n");

	Out.push_str("pub const GRAPH_EDGES:&[GraphEdgeRow] = &[\n");

	for Each in Edges {
		Out.push_str(&format!(
			"\tGraphEdgeRow {{ From:{}, To:{}, Relation:{}, Label:{} }},\n",
			Rust_String(&Each.From),
			Rust_String(&Each.To),
			Rust_String(Each.Relation),
			Rust_String(&Each.Label)
		));
	}

	Out.push_str("];\n\n");

	for (Relation, Marker) in [
		("Owns", "Common::Surface::Graph::Owns"),
		("Encodes", "Common::Surface::Graph::Encodes"),
		("Routes", "Common::Surface::Graph::Routes"),
		("Guards", "Common::Surface::Graph::Guards"),
		("Verifies", "Common::Surface::Graph::Verifies"),
		("Projects", "Common::Surface::Graph::Projects"),
		("Implements", "Common::Surface::Graph::Implements"),
		("Profiles", "Common::Surface::Graph::Profiles"),
		("Measures", "Common::Surface::Graph::Measures"),
		("Derives", "Common::Surface::Graph::Derives"),
		("Versions", "Common::Surface::Graph::Versions"),
	] {
		let Literal = Rust_String(Relation);

		Out.push_str(&format!(
			"/// Typed `{Relation}` edges over the universal graph primitive.\npub fn Graph_{Relation}() -> Vec<Common::Surface::Graph::Edge<{Marker}>> {{\n\tGRAPH_EDGES.iter().filter(|Each| Each.Relation == {Literal}).map(|Each| Common::Surface::Graph::Edge::New(Each.From.to_string(), Each.To.to_string(), Each.Label.to_string())).collect()\n}}\n\n"
		));
	}

	Out.push_str("/// Validates the generated rows and edges through the universal graph evaluator.\npub fn Graph_Validate() -> Result<Common::Surface::Graph::Evaluation, String> {\n\tlet Rows = Rows();\n\tlet Closure = Common::Surface::Closure::Graph::Build(&Rows)?;\n\tCommon::Surface::Closure::Graph::Evaluate(&Closure)\n}\n\n");

	Out.push_str("/// Count of generated SurfaceDescriptor rows as a schema hook.\npub fn Row_Count() -> usize { ROW_COUNT }\n\n");

	Out.push_str("Common::Schema_Instance_Generated!(GeneratedSurfaceSchema, Common::Surface::Descriptor::Struct, Common::Surface::Graph::NodeKind::Enum::SurfaceBoundary, \"SurfaceDescriptor\", &[\"ID\", \"Kind\", \"Pattern\", \"Owner\", \"Tier\", \"Capability\", \"State\", \"Implementation\", \"Verification\"], Rows, Row_Count);\n\n");

	Out.push_str("/// Generated schema instance alias (single generic primitive `Instance<S>`).\npub type GeneratedSurfaceInstance = Common::Surface::Schema::Instance<GeneratedSurfaceSchema>;\n\n");

	Out.push_str("/// Compatibility alias: `GeneratedSurfaceRole` is `GeneratedSurfaceSchema`.\npub type GeneratedSurfaceRole = GeneratedSurfaceSchema;\n\n");

	Out.push_str("/// The generated descriptor row for one address, if present.\npub fn Row_Of(ID:&str) -> Option<Common::Surface::Descriptor::Struct> { Rows().into_iter().find(|Row| Row.ID == ID) }\n\n");

	Out.push_str("/// Owner label of one descriptor row (generic OwnerGate input).\npub fn Owner_Of(ID:&str) -> Option<String> { Row_Of(ID).map(|Row| Row.Owner) }\n\n");

	Out.push_str("/// Codec label of one descriptor row (generic Codec input).\npub fn Codec_Of(ID:&str) -> Option<String> { Row_Of(ID).map(|Row| Row.Codec) }\n\n");

	Out.push_str("/// Router identity `<Kind>/<Shape>` of one descriptor row (generic Router input).\npub fn Route_Of(ID:&str) -> Option<String> { Row_Of(ID).map(|Row| format!(\"{}/{}\", Row.Kind.As_Str(), Row.Shape)) }\n\n");

	Out.push_str("/// Effect policy label of one descriptor row (generic EffectLedger input).\npub fn Effect_Policy_Of(ID:&str) -> Option<String> { Row_Of(ID).map(|Row| Row.EffectPolicy) }\n\n");

	Out.push_str("/// The generic owner gate for one owner label.\npub fn Owner_Gate(Owner:&str) -> Common::Surface::Runtime::FixedOwnerGate { Common::Surface::Runtime::FixedOwnerGate { Owner:Owner.to_string() } }\n\n");

	Out.push_str("/// Admits `Owner` only when it matches the descriptor row's owner.\npub fn Admit_Owner(ID:&str, Owner:&str) -> Result<(), String> {\n\tlet Row = Row_Of(ID).ok_or_else(|| format!(\"surface-descriptor: unknown id `{ID}`\"))?;\n\tlet Gate = Common::Surface::Runtime::FixedOwnerGate { Owner:Row.Owner };\n\tCommon::Surface::Runtime::OwnerGate::Admit(&Gate, Owner)\n}\n");

	Out
}

/// Renders the TypeScript universal Graph edge projection and consumer lookups.
pub fn RenderTs(Edges: &[EdgeRow]) -> String {
	let mut Out = String::new();

	Out.push_str("\nexport interface SurfaceGraphEdgeRow {\n\treadonly From: string;\n\treadonly To: string;\n\treadonly Relation: string;\n\treadonly Label: string;\n}\n\n");

	Out.push_str("export const SurfaceGraphEdges: readonly SurfaceGraphEdgeRow[] = [\n");

	for Each in Edges {
		Out.push_str(&format!(
			"\t{{ From: {}, To: {}, Relation: {}, Label: {} }},\n",
			TS_String(&Each.From),
			TS_String(&Each.To),
			TS_String(Each.Relation),
			TS_String(&Each.Label)
		));
	}

	Out.push_str("];\n\n");

	Out.push_str(&format!("export const SurfaceGraphEdgeCount = {};\n\n", Edges.len()));

	Out.push_str("export const SurfaceGraphByRelation = (Relation: string): readonly SurfaceGraphEdgeRow[] => SurfaceGraphEdges.filter((Each) => Each.Relation === Relation);\n\n");

	Out.push_str("export const SurfaceRowOf = (ID: string): SurfaceDescriptorRow | undefined => SurfaceDescriptorRows.find((Each) => Each.ID === ID);\n\n");

	Out.push_str("export const SurfaceOwnerOf = (ID: string): string | undefined => SurfaceRowOf(ID)?.Owner;\n\n");

	Out.push_str("export const SurfaceCodecOf = (ID: string): string | undefined => SurfaceRowOf(ID)?.Codec;\n\n");

	Out.push_str("export const SurfaceRouteOf = (ID: string): string | undefined => { const Row = SurfaceRowOf(ID); return Row === undefined ? undefined : `${Row.Kind}/${Row.Shape}`; };\n\n");

	Out.push_str("export const SurfaceEffectPolicyOf = (ID: string): string | undefined => SurfaceRowOf(ID)?.EffectPolicy;\n\n");

	Out.push_str("export const SurfaceAdmitOwner = (ID: string, Owner: string): boolean => SurfaceOwnerOf(ID) === Owner;\n");

	Out
}

use std::collections::BTreeSet;

use Common::Surface::Closure::Graph as ClosureGraph;
use Common::Surface::Descriptor;
use Common::Surface::Graph::RelationKind;

