//! # Test::Codegen::TransportManifest::SurfaceGraph: universal Graph edges, projection markers and derived edge rows

/// Every descriptor row yields the derived universal Graph edges 1:1 and
/// validates.
#[test]
fn Graph_Edges_Match_Closure_Graph_One_To_One() {
	let Model = crate::Support::Model::Fn();

	let Root = crate::Support::Root::Fn();

	let Rows =
		::DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn(
			&Model, &Root,
		)
		.expect("surface descriptors derive");

	let Edges =
		::DeriveTransport::Transport::Project::SurfaceGraph::Edges(&Rows)
			.expect("surface graph edges");

	assert!(
		::DeriveTransport::Transport::Project::SurfaceGraph::Validate(
			&Rows, &Edges
		)
		.is_ok()
	);

	let Count = |Relation: &str| -> usize {
		Edges
			.iter()
			.filter(|Each| Each.Body.Relation.As_Str() == Relation)
			.count()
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

	let Profiles =
		Rows.iter().filter(|Row| !Row.Body.Tier.trim().is_empty()).count()
			+ Rows
				.iter()
				.filter(|Row| !Row.Body.Capability.trim().is_empty())
				.count();

	assert_eq!(Count("Profiles"), Profiles);

	let Row = &Rows[0];

	let Find = |Relation: &str, To: &str| {
		Edges.iter().any(|Each| {
			Each.Body.Relation.As_Str() == Relation
				&& Each.Body.Source == Row.NoticeID
				&& Each.Body.Target == To
		})
	};

	assert!(Find("Owns", &format!("Owner/{}", Row.Body.Owner)));

	assert!(Find("Encodes", &format!("Codec/{}", Row.Body.Codec)));

	assert!(Find(
		"Routes",
		&format!("Route/{}/{}", Row.Body.Kind.As_Str(), Row.Body.Shape)
	));

	assert!(Find("Guards", &format!("Guard/{}", Row.Body.Guard)));

	assert!(Find("Verifies", &format!("Test/{}", Row.Body.Tests)));

	assert!(Find("Verifies", &format!("Certificate/{}", Row.Body.Certificate)));

	assert!(Find("Projects", &format!("Projection/{}", Row.Body.Family)));

	assert!(Find(
		"Implements",
		&format!("Implementation/{}", Row.Body.Implementation.As_Str())
	));

	assert!(Find("Derives", &format!("Source/{}", Row.Body.Source)));

	assert!(Find("Versions", &format!("Version/{}", Row.Body.Provenance)));

	assert!(Find("Measures", &format!("Family/{}", Row.Body.Family)));

	assert!(Find("Measures", &format!("Weight/{}", Row.Body.Weight)));
}

/// Negative controls: missing, duplicate, unexpected, unknown, empty-label and
/// orphan edges are refused.
#[test]
fn Graph_Edges_Negative_Controls() {
	let Model = crate::Support::Model::Fn();

	let Root = crate::Support::Root::Fn();

	let Rows =
		::DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn(
			&Model, &Root,
		)
		.expect("surface descriptors derive");

	let Edges =
		::DeriveTransport::Transport::Project::SurfaceGraph::Edges(&Rows)
			.expect("surface graph edges");

	let mut Missing = Edges.clone();

	Missing.pop();

	assert!(
		::DeriveTransport::Transport::Project::SurfaceGraph::Validate(
			&Rows, &Missing
		)
		.is_err()
	);

	let mut Duplicate = Edges.clone();

	Duplicate.push(Edges[0].clone());

	assert!(
		::DeriveTransport::Transport::Project::SurfaceGraph::Validate(
			&Rows, &Duplicate
		)
		.is_err()
	);

	let mut Extra = Edges.clone();

	Extra[0].Body.Target = "Owner/NoSuchOwner".to_string();

	assert!(
		::DeriveTransport::Transport::Project::SurfaceGraph::Validate(
			&Rows, &Extra
		)
		.is_err()
	);

	let mut Unknown = Edges.clone();

	Unknown[0].Body.Relation = Common::Notice::RelationKind::Enum::Owns;

	assert!(
		::DeriveTransport::Transport::Project::SurfaceGraph::Validate(
			&Rows, &Unknown
		)
		.is_err()
	);

	let mut Empty = Edges.clone();

	Empty[0].Body.Label = String::new();

	assert!(
		::DeriveTransport::Transport::Project::SurfaceGraph::Validate(
			&Rows, &Empty
		)
		.is_err()
	);

	let mut Orphan = Edges.clone();

	Orphan[0].Body.Source = "MainThreadProtocol:NoShape.noMember".to_string();

	assert!(
		::DeriveTransport::Transport::Project::SurfaceGraph::Validate(
			&Rows, &Orphan
		)
		.is_err()
	);
}

/// Edge rows and the graph summary publish into the existing SurfaceDescriptor
/// derived kind.
#[test]
fn Graph_Derived_Rows_Publish_Edge_And_Graph_Summary() {
	let Model = crate::Support::Model::Fn();

	let Root = crate::Support::Root::Fn();

	let Rows =
		::DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn(
			&Model, &Root,
		)
		.expect("surface descriptors derive");

	let Edges =
		::DeriveTransport::Transport::Project::SurfaceGraph::Edges(&Rows)
			.expect("surface graph edges");

	let Digest = "00".repeat(32);

	let Graph_Rows =
		::DeriveTransport::Transport::Project::SurfaceGraph::Derived_Rows(
			&Edges, &Digest,
		);

	assert_eq!(Graph_Rows.len(), Edges.len() + 1);

	assert!(Graph_Rows.iter().all(|Row| Row.Validate().is_ok()));

	let Edge_Rows: Vec<_> = Graph_Rows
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

	let Bodies: Vec<Common::Surface::Descriptor::Struct> =
		Rows.iter().map(|Row| Row.Body.clone()).collect();

	let Measured = Common::Surface::Measurement::Struct::Count(&Bodies);

	let All =
		::DeriveTransport::Transport::Project::SurfaceDescriptor::Store::DerivedRows::Fn(
			&Rows, &Measured, &Digest,
		)
		.expect("surface descriptor derived rows");

	assert!(All.iter().any(|Row| Row.Key == "Summary"));

	assert!(All.iter().any(|Row| Row.Key == "GraphSummary"));

	assert_eq!(
		All.iter().filter(|Row| Row.Column_Text("RowKind") == "Edge").count(),
		Edges.len()
	);
}

use bbtree::unsync::BBTreeSet;
