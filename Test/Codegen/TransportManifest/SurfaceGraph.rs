//! # Test::Codegen::TransportManifest::SurfaceGraph: universal Graph edges, projection markers and derived edge rows

/// Every descriptor row yields the derived universal Graph edges 1:1 and validates.
#[test]
fn Graph_Edges_Match_Closure_Graph_One_To_One() {
	let Model = crate::Support::Model::Fn();

	let Root = crate::Support::Root::Fn();

	let Rows = ::DeriveTransport::Transport::Project::SurfaceDescriptor::Fn(&Model, &Root)
		.expect("surface descriptors derive");

	let Edges = ::DeriveTransport::Transport::Project::SurfaceGraph::Edges(&Rows);

	assert!(::DeriveTransport::Transport::Project::SurfaceGraph::Validate(&Rows, &Edges).is_ok());

	let Count = |Relation: &str| -> usize {
		Edges.iter().filter(|Each| Each.Relation == Relation).count()
	};

	assert_eq!(Count("Owns"), Rows.len());

	assert_eq!(Count("Encodes"), Rows.len());

	assert_eq!(Count("Routes"), Rows.len());

	assert_eq!(Count("Guards"), Rows.len());

	assert_eq!(Count("Verifies"), Rows.len() * 2);

	assert_eq!(Count("Projects"), Rows.len());

	assert_eq!(Count("Implements"), Rows.len());

	assert_eq!(Count("Derives"), Rows.len());

	assert_eq!(Count("Versions"), Rows.len());

	assert_eq!(Count("Measures"), Rows.len() * 2);

	let Profiles = Rows.iter().filter(|Row| !Row.Tier.trim().is_empty()).count()
		+ Rows.iter().filter(|Row| !Row.Capability.trim().is_empty()).count();

	assert_eq!(Count("Profiles"), Profiles);

	let Row = &Rows[0];

	let Find = |Relation: &str, To: &str| {
		Edges
			.iter()
			.any(|Each| Each.Relation == Relation && Each.From == Row.ID && Each.To == To)
	};

	assert!(Find("Owns", &format!("Owner/{}", Row.Owner)));

	assert!(Find("Encodes", &format!("Codec/{}", Row.Codec)));

	assert!(Find("Routes", &format!("Route/{}/{}", Row.Kind.As_Str(), Row.Shape)));

	assert!(Find("Guards", &format!("Guard/{}", Row.Guard)));

	assert!(Find("Verifies", &format!("Test/{}", Row.Tests)));

	assert!(Find("Verifies", &format!("Certificate/{}", Row.Certificate)));

	assert!(Find("Projects", &format!("Projection/{}", Row.Family)));

	assert!(Find("Implements", &format!("Implementation/{}", Row.Implementation.As_Str())));

	assert!(Find("Derives", &format!("Source/{}", Row.Source)));

	assert!(Find("Versions", &format!("Version/{}", Row.Provenance)));

	assert!(Find("Measures", &format!("Family/{}", Row.Family)));

	assert!(Find("Measures", &format!("Weight/{}", Row.Weight)));
}

/// Negative controls: missing, duplicate, unexpected, unknown, empty-label and orphan edges are refused.
#[test]
fn Graph_Edges_Negative_Controls() {
	let Model = crate::Support::Model::Fn();

	let Root = crate::Support::Root::Fn();

	let Rows = ::DeriveTransport::Transport::Project::SurfaceDescriptor::Fn(&Model, &Root)
		.expect("surface descriptors derive");

	let Edges = ::DeriveTransport::Transport::Project::SurfaceGraph::Edges(&Rows);

	let mut Missing = Edges.clone();

	Missing.pop();

	assert!(::DeriveTransport::Transport::Project::SurfaceGraph::Validate(&Rows, &Missing).is_err());

	let mut Duplicate = Edges.clone();

	Duplicate.push(Edges[0].clone());

	assert!(::DeriveTransport::Transport::Project::SurfaceGraph::Validate(&Rows, &Duplicate).is_err());

	let mut Extra = Edges.clone();

	Extra[0].To = "Owner/NoSuchOwner".to_string();

	assert!(::DeriveTransport::Transport::Project::SurfaceGraph::Validate(&Rows, &Extra).is_err());

	let mut Unknown = Edges.clone();

	Unknown[0].Relation = "NotARelation";

	assert!(::DeriveTransport::Transport::Project::SurfaceGraph::Validate(&Rows, &Unknown).is_err());

	let mut Empty = Edges.clone();

	Empty[0].Label = String::new();

	assert!(::DeriveTransport::Transport::Project::SurfaceGraph::Validate(&Rows, &Empty).is_err());

	let mut Orphan = Edges.clone();

	Orphan[0].From = "MainThreadProtocol:NoShape.noMember".to_string();

	assert!(::DeriveTransport::Transport::Project::SurfaceGraph::Validate(&Rows, &Orphan).is_err());
}

/// Both generated projections carry the graph edge constants, evaluator and consumer lookups.
#[test]
fn Graph_Projections_Emit_Typed_Edges_And_Consumer_Lookups() {
	let Model = crate::Support::Model::Fn();

	let Root = crate::Support::Root::Fn();

	let Rows = ::DeriveTransport::Transport::Project::SurfaceDescriptor::Fn(&Model, &Root)
		.expect("surface descriptors derive");

	let Rust_Text = ::DeriveTransport::Transport::Project::SurfaceDescriptor::RenderRust(&Rows);

	let Ts_Text = ::DeriveTransport::Transport::Project::SurfaceDescriptor::RenderTs(&Rows);

	for Marker in [
		"GRAPH_EDGE_COUNT",
		"pub const GRAPH_EDGES",
		"pub fn Graph_Owns()",
		"pub fn Graph_Validate()",
		"Schema_Instance_Generated!",
		"pub fn Row_Of",
		"pub fn Owner_Of",
		"pub fn Codec_Of",
		"pub fn Route_Of",
		"pub fn Effect_Policy_Of",
		"pub fn Owner_Gate",
		"pub fn Admit_Owner",
	] {
		assert!(Rust_Text.contains(Marker), "Rust projection lacks {Marker}");
	}

	for Marker in [
		"SurfaceGraphEdges",
		"SurfaceGraphEdgeCount",
		"SurfaceGraphByRelation",
		"SurfaceRowOf",
		"SurfaceOwnerOf",
		"SurfaceCodecOf",
		"SurfaceRouteOf",
		"SurfaceEffectPolicyOf",
		"SurfaceAdmitOwner",
	] {
		assert!(Ts_Text.contains(Marker), "TS projection lacks {Marker}");
	}
}

/// Edge rows and the graph summary publish into the existing SurfaceDescriptor derived kind.
#[test]
fn Graph_Derived_Rows_Publish_Edge_And_Graph_Summary() {
	let Model = crate::Support::Model::Fn();

	let Root = crate::Support::Root::Fn();

	let Rows = ::DeriveTransport::Transport::Project::SurfaceDescriptor::Fn(&Model, &Root)
		.expect("surface descriptors derive");

	let Edges = ::DeriveTransport::Transport::Project::SurfaceGraph::Edges(&Rows);

	let Digest = "00".repeat(32);

	let Graph_Rows = ::DeriveTransport::Transport::Project::SurfaceGraph::Derived_Rows(&Edges, &Digest);

	assert_eq!(Graph_Rows.len(), Edges.len() + 1);

	assert!(Graph_Rows.iter().all(|Row| Row.Validate().is_ok()));

	let Edge_Rows:Vec<_> = Graph_Rows
		.iter()
		.filter(|Row| Row.Column_Text("RowKind") == "Edge")
		.collect();

	assert_eq!(Edge_Rows.len(), Edges.len());

	assert_eq!(
		Edge_Rows
			.iter()
			.map(|Row| Row.Key.clone())
			.collect::<BBTreeSet<_>>()
			.len(),
		Edges.len()
	);

	let Summary = Graph_Rows
		.iter()
		.find(|Row| Row.Key == "GraphSummary")
		.expect("graph summary");

	assert_eq!(Summary.Column_Unsigned("Total"), Edges.len());

	let Measured = Common::Surface::Measurement::Struct::Count(&Rows);

	let All = ::DeriveTransport::Transport::Project::SurfaceDescriptor::Derived_Rows(&Rows, &Measured, &Digest);

	assert!(All.iter().any(|Row| Row.Key == "Summary"));

	assert!(All.iter().any(|Row| Row.Key == "GraphSummary"));

	assert_eq!(
		All.iter()
			.filter(|Row| Row.Column_Text("RowKind") == "Edge")
			.count(),
		Edges.len()
	);
}

use bbtree::unsync::BBTreeSet;

