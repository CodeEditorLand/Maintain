//! # DeriveTransport::Transport::Project::SurfaceGraph: universal Graph edges and descriptor-driven consumer projections
//!
//! ## Contract
//!
//! - Edges(Rows) -> Result<Vec<EdgeRow>, String> builds the canonical
//!   descriptor graph through Common::Surface::Gap::Graph::Build (the ONE
//!   relation derivation owner) and projects its typed Link<R> vectors
//!   (Owns/Encodes/Routes/Guards/Verifies/Implements/
//!   Projects/Derives/Profiles/Versions/Measures) into canonical Container edge
//!   rows (EdgeRow = Common::Notice::Container<EdgeKind>, body EdgeFields {
//!   Relation: Common::Notice::RelationKind::Enum, Source, Target, Label }). No
//!   second relation mapping exists.
//! - Validate(Rows, Edges) validates rows through
//!   Surface::Validate::Rows/Notice_Row, builds and evaluates the canonical
//!   graph (Gap::Graph::Build/Evaluate), derives the expected edges from the
//!   graph and requires 1:1 Link equality (missing, extra, duplicate, empty or
//!   orphan edges refused).
//! - Derived_Rows(Edges, Digest) publishes one RowKind = "Edge" row per edge
//!   and one GraphSummary row (ContainerCount Total, ContainerWeight Weight)
//!   into Store::Derived::Kind::Container.
//! - RenderRust(Edges) / RenderTs(Edges) emit the typed edge constants,
//!   canonical Common::Notice::Link<R> accessors, the graph evaluator and the
//!   consumer lookups (Row_Of, Owner_Of, Codec_Of, Route_Of, Effect_Policy_Of,
//!   Owner_Gate, Admit_Owner; TS SurfaceRowOf, SurfaceOwnerOf, SurfaceCodecOf,
//!   SurfaceRouteOf, SurfaceEffectPolicyOf, SurfaceAdmitOwner) over
//!   Row.NoticeID/Row.Body.* only.
//! - Shared string escaping comes from Generator::Projection.
//!
//! ## Limits
//!
//! - Pure projection over the derived rows; the caller (CodegenTransport)
//!   validates before emission and publishes after a real write.

use Generator::Projection::{Rust_String, TS_String};

/// Typed edge body row: closed relation marker + source/target/label.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EdgeFields {
	/// Closed relation marker.
	pub Relation: Common::Notice::RelationKind::Enum,

	/// Source descriptor NoticeID.
	pub Source: String,

	/// Typed relation target node identity.
	pub Target: String,

	/// Relation label (owner, codec, router identity, guard, test,
	/// certificate, ...).
	pub Label: String,
}

/// Edge Container subject kind: EdgeRow = Common::Notice::Container<EdgeKind>.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EdgeKind;

impl Common::Notice::Kind for EdgeKind {
	type Body = EdgeFields;

	type Status = Common::Notice::NoticeStatus::Enum;

	type Authority = String;

	type Rule = Common::Notice::RuleFields;

	type Origin = Common::Notice::OriginFields;

	type Measure = Common::Notice::ContainerMeasure;

	type Context = Common::Notice::ContextFields;

	type Link = Common::Notice::LinkFields;

	type Ability = Common::Notice::AbilityFields;

	type View = Common::Notice::ViewFields;

	type Store = Common::Notice::StoreFields;

	type Layout = Common::Notice::LayoutFields;

	type Wire = Common::Notice::WireFields;

	type Shape = Common::Notice::ShapeFields;

	type Channel = Common::Notice::Channel;

	type Facets = Common::Notice::NoFacets;

	const Name: &'static str = "SurfaceGraphEdge";
}

/// One derived universal Graph edge row: canonical Container row.
pub type EdgeRow = Common::Notice::Container<EdgeKind>;

/// Builds one canonical edge Container row.
fn Edge_Row(
	Relation: Common::Notice::RelationKind::Enum,

	Source: &str,

	Target: String,

	Label: String,
) -> EdgeRow {
	let NoticeID = format!("Edge/{}:{}->{}", Relation.As_Str(), Source, Target);

	EdgeRow::From_Body(
		NoticeID,
		EdgeFields { Relation, Source: Source.to_string(), Target, Label },
	)
}

fn Collect_Links<R: Common::Notice::Relation>(
	Out: &mut Vec<EdgeRow>,

	Links: &[Common::Notice::Link<R>],
) {
	for Link in Links {
		let Body = &Link.Body;

		Out.push(Edge_Row(
			Body.Relation,
			&Body.From,
			Body.To.clone(),
			Body.Label.clone(),
		));
	}
}

/// Projects the canonical Gap::Graph::Struct typed Link<R> vectors into edge
/// rows.
pub fn Edges_From_Graph(
	Graph: &Common::Surface::Gap::Graph::GapGraphRow,
) -> Vec<EdgeRow> {
	let mut Out: Vec<EdgeRow> = Vec::new();

	Collect_Links(&mut Out, &Graph.Owns);

	Collect_Links(&mut Out, &Graph.Encodes);

	Collect_Links(&mut Out, &Graph.Routes);

	Collect_Links(&mut Out, &Graph.Guards);

	Collect_Links(&mut Out, &Graph.Verifies);

	Collect_Links(&mut Out, &Graph.Implements);

	Collect_Links(&mut Out, &Graph.Projects);

	Collect_Links(&mut Out, &Graph.Derives);

	Collect_Links(&mut Out, &Graph.Profiles);

	Collect_Links(&mut Out, &Graph.Versions);

	Collect_Links(&mut Out, &Graph.Measures);

	Out
}

/// Builds the canonical descriptor graph and emits its typed edge rows.
pub fn Edges(
	Rows: &[Common::Notice::SurfaceDescriptor],
) -> Result<Vec<EdgeRow>, String> {
	let Bodies: Vec<Common::Surface::Descriptor::Struct> =
		Rows.iter().map(|Row| Row.Body.clone()).collect();

	let Graph = Common::Surface::Gap::Graph::Build(&Bodies)?;

	Ok(Edges_From_Graph(&Graph))
}

/// Validates rows and generated edges through the canonical graph evaluator and
/// requires the generated edges to equal the graph-derived edges 1:1.
pub fn Validate(
	Rows: &[Common::Notice::SurfaceDescriptor],

	Edges: &[EdgeRow],
) -> Result<(), String> {
	let Bodies: Vec<Common::Surface::Descriptor::Struct> =
		Rows.iter().map(|Row| Row.Body.clone()).collect();

	Common::Surface::Validate::Rows(&Bodies)?;

	for Row in Rows {
		Common::Surface::Validate::Notice_Row(Row)?;
	}

	let Graph = Common::Surface::Gap::Graph::Build(&Bodies)?;

	let _Measured = Common::Surface::Gap::Graph::Evaluate(&Graph)?;

	let mut Expected: BTreeSet<(String, String, String, String)> =
		BTreeSet::new();

	for Each in Edges_From_Graph(&Graph) {
		let Body = &Each.Body;

		Expected.insert((
			Body.Relation.As_Str().to_string(),
			Body.Source.clone(),
			Body.Target.clone(),
			Body.Label.clone(),
		));
	}

	let Surface_IDs: BTreeSet<&str> =
		Rows.iter().map(|Row| Row.NoticeID.as_str()).collect();

	let mut Actual: BTreeSet<(String, String, String, String)> =
		BTreeSet::new();

	for Each in Edges {
		let Body = &Each.Body;

		if Body.Source.trim().is_empty()
			|| Body.Target.trim().is_empty()
			|| Body.Label.trim().is_empty()
		{
			return Err(format!(
				"surface-graph: edge '{}' -> '{}' has an empty endpoint or label",
				Body.Source, Body.Target
			));
		}

		if !Surface_IDs.contains(Body.Source.as_str()) {
			return Err(format!(
				"surface-graph: edge '{}' -> '{}' has no descriptor row source",
				Body.Source, Body.Target
			));
		}

		if !Actual.insert((
			Body.Relation.As_Str().to_string(),
			Body.Source.clone(),
			Body.Target.clone(),
			Body.Label.clone(),
		)) {
			return Err(format!(
				"surface-graph: duplicate edge '{}' -> '{}' ({})",
				Body.Source,
				Body.Target,
				Body.Relation.As_Str()
			));
		}
	}

	if let Some(Missing) = Expected.difference(&Actual).next() {
		return Err(format!(
			"surface-graph: missing edge '{}': {} -> {} (label '{}')",
			Missing.0, Missing.1, Missing.2, Missing.3
		));
	}

	if let Some(Extra) = Actual.difference(&Expected).next() {
		return Err(format!(
			"surface-graph: unexpected edge '{}': {} -> {} (label '{}')",
			Extra.0, Extra.1, Extra.2, Extra.3
		));
	}

	Ok(())
}

/// Projects generated edges to Store::Derived::Kind::Container rows
/// (RowKind = "Edge") plus one GraphSummary row.
pub fn Derived_Rows(
	Edges: &[EdgeRow],

	Source_Digest: &str,
) -> Vec<Store::Derived::Row::DerivedRowType> {
	let Provenance = "Maintain.Codegen.Transport@SurfaceGraph/1";

	let mut Out: Vec<Store::Derived::Row::DerivedRowType> =
		Vec::with_capacity(Edges.len() + 1);

	for Each in Edges {
		let Body = &Each.Body;

		let Values = vec![
			Text_Column("Certificate", "Land.SurfaceDescriptor/1"),
			Text_Column("ID", &Each.NoticeID),
			Text_Column("Kind", Body.Relation.As_Str()),
			Text_Column("Member", &Body.Target),
			Text_Column("Provenance", Provenance),
			Text_Column("RowKind", "Edge"),
			Text_Column("Shape", &Body.Source),
			Text_Column("Source", &Body.Label),
			Text_Column(
				"Tests",
				"Element/Maintain/Test/Codegen/TransportManifest",
			),
			Unsigned_Column("Weight", 1),
		];

		Out.push(Store::Derived::Row::DerivedRowType {
			Kind: Store::Derived::Kind::DerivedKindEnum::Container,
			Key: Each.NoticeID.clone(),
			Values,
			Provenance: Provenance.to_string(),
			Source_Digest: Source_Digest.to_string(),
		});
	}

	let Total = Common::Notice::ContainerCount::New(Edges.len() as u64);

	let Weight = Common::Notice::ContainerWeight::New(Total.Value());

	Out.push(Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::Container,
		Key: String::from("GraphSummary"),
		Values: vec![
			Text_Column("ID", "GraphSummary"),
			Text_Column("Provenance", Provenance),
			Text_Column("RowKind", "GraphSummary"),
			Unsigned_Column("Total", Total.Value()),
			Unsigned_Column("Weight", Weight.Value()),
		],
		Provenance: Provenance.to_string(),
		Source_Digest: Source_Digest.to_string(),
	});

	Out
}

fn Text_Column(
	Name: &str,

	Value: &str,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	}
}

fn Unsigned_Column(
	Name: &str,

	Value: u64,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Unsigned(Value),
	}
}

/// Renders the Rust universal Graph edge projection, evaluator and consumer
/// lookups.
pub fn RenderRust(Edges: &[EdgeRow]) -> String {
	let mut Out = String::new();

	Out.push_str("\n/// Number of generated universal Graph edges.\n");

	Out.push_str(&format!(
		"pub const GRAPH_EDGE_COUNT:usize = {}usize;\n\n",
		Edges.len()
	));

	Out.push_str("/// One generated universal Graph edge body row (descriptor NoticeID -> typed relation target).\n");

	Out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n");

	Out.push_str("pub struct GraphEdgeBody {\n\tpub NoticeID:&'static str,\n\tpub Relation:&'static str,\n\tpub Source:&'static str,\n\tpub Target:&'static str,\n\tpub Label:&'static str,\n}\n\n");

	Out.push_str("/// Every generated universal Graph edge: Owns/Encodes/Routes/Guards/Verifies/Projects/Implements/Profiles/Measures/Derives/Versions.\n");

	Out.push_str("pub const GRAPH_EDGES:&[GraphEdgeBody] = &[\n");

	for Each in Edges {
		let Body = &Each.Body;

		Out.push_str(&format!(
			"\tGraphEdgeBody {{ NoticeID:{}, Relation:{}, Source:{}, Target:{}, Label:{} }},\n",

			Rust_String(&Each.NoticeID),

			Rust_String(Body.Relation.As_Str()),

			Rust_String(&Body.Source),

			Rust_String(&Body.Target),

			Rust_String(&Body.Label)
		));
	}

	Out.push_str("];\n\n");

	for (Relation, Marker) in [
		("Owns", "Common::Notice::Owns"),
		("Encodes", "Common::Notice::Encodes"),
		("Routes", "Common::Notice::Routes"),
		("Guards", "Common::Notice::Guards"),
		("Verifies", "Common::Notice::Verifies"),
		("Projects", "Common::Notice::Projects"),
		("Implements", "Common::Notice::Implements"),
		("Profiles", "Common::Notice::Profiles"),
		("Measures", "Common::Notice::Measures"),
		("Derives", "Common::Notice::Derives"),
		("Versions", "Common::Notice::Versions"),
	] {
		let Literal = Rust_String(Relation);

		Out.push_str(&format!(
			"/// Typed {Relation} links over the canonical Notice Link primitive.\npub fn Graph_{Relation}() -> Vec<Common::Notice::Link<{Marker}>> {{\n\tGRAPH_EDGES.iter().filter(|Each| Each.Relation == {Literal}).map(|Each| Common::Notice::Link::<{Marker}>::New(Each.Source.to_string(), Each.Target.to_string(), Each.Label.to_string())).collect()\n}}\n\n"
		));
	}

	Out.push_str("/// Validates the generated rows and edges through the canonical graph evaluator.\npub fn Graph_Validate() -> Result<(), String> {\n\tlet Rows = Rows();\n\tlet Bodies:Vec<Common::Surface::Descriptor::Struct> = Rows.into_iter().map(|Row| Row.Body).collect();\n\tlet Graph = Common::Surface::Gap::Graph::Build(&Bodies)?;\n\tlet _Measured = Common::Surface::Gap::Graph::Evaluate(&Graph)?;\n\tOk(())\n}\n\n");

	Out.push_str("/// Count of generated SurfaceDescriptor rows.\npub fn Row_Count() -> usize { ROW_COUNT }\n\n");

	Out.push_str("/// The generated descriptor row for one address, if present.\npub fn Row_Of(ID:&str) -> Option<Common::Notice::SurfaceDescriptor> { Rows().into_iter().find(|Row| Row.NoticeID == ID) }\n\n");

	Out.push_str("/// Owner label of one descriptor row (generic OwnerGate input).\npub fn Owner_Of(ID:&str) -> Option<String> { Row_Of(ID).map(|Row| Row.Body.Owner) }\n\n");

	Out.push_str("/// Codec label of one descriptor row (generic Codec input).\npub fn Codec_Of(ID:&str) -> Option<String> { Row_Of(ID).map(|Row| Row.Body.Codec) }\n\n");

	Out.push_str("/// Router identity <Kind>/<Shape> of one descriptor row (generic Router input).\npub fn Route_Of(ID:&str) -> Option<String> { Row_Of(ID).map(|Row| format!(\"{}/{}\", Row.Body.Kind.As_Str(), Row.Body.Shape)) }\n\n");

	Out.push_str("/// Effect policy label of one descriptor row (generic EffectLedger input).\npub fn Effect_Policy_Of(ID:&str) -> Option<String> { Row_Of(ID).map(|Row| Row.Body.EffectPolicy) }\n\n");

	Out.push_str("/// The generic owner gate for one owner label.\npub fn Owner_Gate(Owner:&str) -> Common::Surface::Runtime::FixedOwnerGate { Common::Surface::Runtime::FixedOwnerGate { Owner:Owner.to_string() } }\n\n");

	Out.push_str("/// Admits Owner only when it matches the descriptor row's owner.\npub fn Admit_Owner(ID:&str, Owner:&str) -> Result<(), String> {\n\tlet Row = Row_Of(ID).ok_or_else(|| format!(\"surface-descriptor: unknown id {ID}\"))?;\n\tlet Gate = Common::Surface::Runtime::FixedOwnerGate { Owner:Row.Body.Owner };\n\tCommon::Surface::Runtime::OwnerGate::Admit(&Gate, Owner)\n}\n");

	Out
}

/// Renders the TypeScript universal Graph edge projection and consumer lookups.
pub fn RenderTs(Edges: &[EdgeRow]) -> String {
	let mut Out = String::new();

	Out.push_str("\nexport interface SurfaceGraphEdgeBody {\n\treadonly Relation: string;\n\treadonly Source: string;\n\treadonly Target: string;\n\treadonly Label: string;\n}\n\n");

	Out.push_str("export interface SurfaceGraphEdgeRow {\n\treadonly NoticeID: string;\n\treadonly Body: SurfaceGraphEdgeBody;\n}\n\n");

	Out.push_str(
		"export const SurfaceGraphEdges: readonly SurfaceGraphEdgeRow[] = [\n",
	);

	for Each in Edges {
		let Body = &Each.Body;

		Out.push_str(&format!(
			"\t{{ NoticeID: {}, Body: {{ Relation: {}, Source: {}, Target: {}, Label: {} }} }},\n",

			TS_String(&Each.NoticeID),

			TS_String(Body.Relation.As_Str()),

			TS_String(&Body.Source),

			TS_String(&Body.Target),

			TS_String(&Body.Label)
		));
	}

	Out.push_str("];\n\n");

	Out.push_str(&format!(
		"export const SurfaceGraphEdgeCount = {};\n\n",
		Edges.len()
	));

	Out.push_str("export const SurfaceGraphByRelation = (Relation: string): readonly SurfaceGraphEdgeRow[] => SurfaceGraphEdges.filter((Each) => Each.Body.Relation === Relation);\n\n");

	Out.push_str("export const SurfaceRowOf = (ID: string): SurfaceDescriptor | undefined => SurfaceDescriptorRows.find((Each) => Each.NoticeID === ID);\n\n");

	Out.push_str("export const SurfaceOwnerOf = (ID: string): string | undefined => SurfaceRowOf(ID)?.Body.Owner;\n\n");

	Out.push_str("export const SurfaceCodecOf = (ID: string): string | undefined => SurfaceRowOf(ID)?.Body.Codec;\n\n");

	Out.push_str("export const SurfaceRouteOf = (ID: string): string | undefined => { const Row = SurfaceRowOf(ID); return Row === undefined ? undefined : `${Row.Body.Kind}/${Row.Body.Shape}`; };

");

	Out.push_str("export const SurfaceEffectPolicyOf = (ID: string): string | undefined => SurfaceRowOf(ID)?.Body.EffectPolicy;\n\n");

	Out.push_str("export const SurfaceAdmitOwner = (ID: string, Owner: string): boolean => SurfaceOwnerOf(ID) === Owner;\n");

	Out
}

use std::collections::BTreeSet;
