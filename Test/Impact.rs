//! # Test::Impact: incremental impact graph, selection equivalence, shards and persistence
//!
//! ## Contract
//!
//! - `Impact::Query` and `Impact::Query_Request` selection columns are exactly
//!   `Validate::Select::Build` / `Build_With_Changed` for the same inputs; the
//!   graph adds `Fact_Families`, `Producers`, `Artifacts`, `Stages` and
//!   `Shards` from the Rest fact-family declaration and the typed graph rows.
//! - `Rest::Fact::Family::Of` maps upstream TypeScript candidates, side-pass
//!   files, collector code, generated outputs and `Target/Knowledge.redb`
//!   selectors to fact families and excludes upstream test fixtures.
//! - Graph closure keeps a visited set and terminates on cyclic
//!   producer/artifact metadata; renamed paths are mapped on both sides.
//! - `Impact::Persist` / `Impact::Load` persist the compact typed rows through
//!   `Hosted::Stage::Cache`; the canonical codec round-trips and refuses
//!   truncated, trailing or non-canonical bytes.
//! - `Impact::Closure` / `Closure_JSON` / `Closure_From_Plan` / `Query_Plan`
//!   expose the same closure in reports with deterministic reasons and
//!   cross-owner/cross-shard invalidation edges; `Test::Impact::Plan` carries
//!   the closure in its JSON report.
//! - `MUST` use the real Land root for metadata selection tests and a scratch
//!   root with isolated shared-cache environment for persistence tests.
//!
//! ## Limits
//!
//! - No build, cargo, test or gate command is executed; the persistence test
//!   isolates `LAND_SHARED_CACHE` and `LAND_REACTOR_BUILD` under one serial
//!   guard.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};

use LibraryMaintain::Validate::{
	Impact::{self, Graph, Persist, Shards},
	Select,
};

fn Root() -> PathBuf { Runtime::Root::Fn::Fn().expect("Land root") }

fn Names(List: &[Select::Selected]) -> Vec<String> {
	List.iter().map(|Each| Each.Name.clone()).collect()
}

fn Assert_Equivalent(Root: &Path, Changed: &[String], Query: &Impact::Query) {
	let Plan = Select::Build_With_Changed(
		Root,
		&Select::Request { Affected: Changed.to_vec(), ..Default::default() },
		Vec::new(),
	)
	.expect("select plan");

	assert_eq!(Query.Plan, Plan);

	assert_eq!(Query.Mode, Plan.Mode);

	assert_eq!(Query.Changed, Plan.Changed);

	assert_eq!(Query.Unmapped, Plan.Unmapped);

	assert_eq!(Query.Full_Fallback, Plan.Mode == Select::Mode::Full_Fallback);

	assert_eq!(
		Query.Owners,
		Plan.Owners.iter().map(|Each| Each.Name.clone()).collect::<Vec<_>>()
	);

	assert_eq!(Query.Validators, Names(&Plan.Validators));

	assert_eq!(Query.Gates, Names(&Plan.Gates));

	assert_eq!(Query.Rows, Names(&Plan.Rows));

	assert_eq!(Query.Unit_Tests, Names(&Plan.Unit_Tests));

	assert_eq!(Query.Vitest_Tests, Names(&Plan.Vitest_Tests));

	assert_eq!(Query.Scenarios, Names(&Plan.Scenarios));

	assert_eq!(Query.Probes, Names(&Plan.Probes));
}

#[test]
fn impact_maps_upstream_file_to_fact_families_producers_stages_and_shards() {
	let Root = Root();

	let Changed = vec![String::from(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
	)];

	let Query = Impact::Query(&Root, &Changed).expect("impact query");

	assert!(
		Query.Fact_Families.iter().any(|Each| Each == "VSCodeSchema"),
		"{:?}",
		Query.Fact_Families
	);

	assert!(
		Query.Fact_Families.iter().any(|Each| Each == "Service"),
		"{:?}",
		Query.Fact_Families
	);

	assert!(
		Query.Fact_Families.iter().any(|Each| Each == "Contribution"),
		"{:?}",
		Query.Fact_Families
	);

	assert!(
		Query.Producers.iter().any(|Each| Each == "Maintain.Codegen.Protocol"),
		"{:?}",
		Query.Producers
	);

	assert!(
		Query
			.Artifacts
			.iter()
			.any(|Each| Each == "Target/Knowledge.redb#DerivedProtocol"),
		"{:?}",
		Query.Artifacts
	);

	assert!(
		Query.Stages.iter().any(|Each| Each == "rest-inspect-fact"),
		"{:?}",
		Query.Stages
	);

	assert!(
		Query.Stages.iter().any(|Each| Each == "codegen"),
		"{:?}",
		Query.Stages
	);

	for ID in &Query.Stages {
		let Node = LibraryMaintain::Build::Pipeline::Stage::From_ID(ID)
			.unwrap_or_else(|| {
				panic!(
					"impact stage {ID} must resolve through Build::Pipeline::Stage"
				)
			});

		assert_eq!(Node.ID(), ID);

		assert_eq!(Node.Checkpoint_Key(), ID);
	}

	let Ordered: Vec<String> = LibraryMaintain::Build::Pipeline::Stage::All()
		.iter()
		.map(|Each| Each.ID().to_string())
		.filter(|Each| Query.Stages.contains(Each))
		.collect();

	assert_eq!(
		Query.Stages, Ordered,
		"impact stages must follow Build::Pipeline DAG order"
	);

	assert!(
		Query.Shards.iter().any(|Each| Each == "Upstream"),
		"{:?}",
		Query.Shards
	);

	assert!(
		Query.Shards.iter().any(|Each| Each == "Contract"),
		"{:?}",
		Query.Shards
	);

	Assert_Equivalent(&Root, &Changed, &Query);

	let Again = Impact::Query(&Root, &Changed).expect("impact query again");

	assert_eq!(Query, Again);
}

#[test]
fn impact_query_for_owner_matches_select_and_maps_fact_families() {
	let Root = Root();

	let Request = Select::Request {
		Owners: vec![String::from("Maintain")],

		..Default::default()
	};

	let Query = Impact::Query_Request(&Root, &Request).expect("owner impact");

	let Plan = Select::Build(&Root, &Request).expect("owner plan");

	assert_eq!(Query.Plan, Plan);

	assert_eq!(Query.Mode, Plan.Mode);

	assert_eq!(Query.Validators, Names(&Plan.Validators));

	assert_eq!(Query.Gates, Names(&Plan.Gates));

	assert_eq!(Query.Unit_Tests, Names(&Plan.Unit_Tests));

	assert!(
		Query.Fact_Families.iter().any(|Each| Each == "VSCodeSchema"),
		"{:?}",
		Query.Fact_Families
	);

	assert!(
		Query.Producers.iter().any(|Each| Each == "Maintain.Codegen.Protocol"),
		"{:?}",
		Query.Producers
	);

	assert!(
		Query.Stages.iter().any(|Each| Each == "codegen"),
		"{:?}",
		Query.Stages
	);

	assert!(
		Query.Stages.iter().any(|Each| Each == "gate"),
		"{:?}",
		Query.Stages
	);

	assert!(!Query.Shards.is_empty(), "{:?}", Query.Shards);
}

#[test]
fn impact_query_for_generator_maps_fact_families_and_matches_select() {
	let Root = Root();

	let Request = Select::Request {
		Generators: vec![String::from("Maintain.Codegen.Protocol")],

		..Default::default()
	};

	let Query =
		Impact::Query_Request(&Root, &Request).expect("generator impact");

	let Plan = Select::Build(&Root, &Request).expect("generator plan");

	assert_eq!(Query.Plan, Plan);

	assert_eq!(Query.Mode, Select::Mode::Selected);

	assert_eq!(Query.Validators, Names(&Plan.Validators));

	assert_eq!(Query.Gates, Names(&Plan.Gates));

	assert!(
		Query.Producers.iter().any(|Each| Each == "Maintain.Codegen.Protocol"),
		"{:?}",
		Query.Producers
	);

	assert!(
		Query.Fact_Families.iter().any(|Each| Each == "VSCodeSchema"),
		"{:?}",
		Query.Fact_Families
	);

	assert!(
		Query
			.Artifacts
			.iter()
			.any(|Each| Each == "Target/Knowledge.redb#DerivedProtocol"),
		"{:?}",
		Query.Artifacts
	);

	assert!(
		Query.Stages.iter().any(|Each| Each == "codegen"),
		"{:?}",
		Query.Stages
	);

	assert!(
		Query.Gates.iter().any(|Each| Each == "CodegenCheck"),
		"{:?}",
		Query.Gates
	);

	assert!(
		Query.Shards.iter().any(|Each| Each == "Upstream"),
		"{:?}",
		Query.Shards
	);

	assert!(
		Query.Shards.iter().any(|Each| Each == "Derived"),
		"{:?}",
		Query.Shards
	);
}

#[test]
fn fact_family_declaration_maps_sources_selectors_outputs_and_excludes_test_fixtures()
 {
	let Root = Root();

	let Has = |File: &str, Name: &str| {
		Rest::Fact::Family::Of(File).iter().any(|Each| Each.Name == Name)
	};

	assert!(Has(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
		"VSCodeSchema",
	));

	assert!(Has(
		"Element/Sky/Source/Shell/RouteShell/Value/ShellTable.ts",
		"RouteShell",
	));

	assert!(Has(
		"Element/Wind/Source/Configuration/RouteCatalog.ts",
		"RouteShell"
	));

	assert!(Has(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/Matches.rs",
		"EffectClaim",
	));

	assert!(Has("Element/Mountain/tauri.conf.json", "TauriConfig"));

	assert!(Has(
		"Dependency/Microsoft/Dependency/Editor/extensions/theme-defaults/package.json",
		"Contribution",
	));

	assert!(Has(
		"Dependency/Microsoft/Dependency/Editor/extensions/theme-defaults/package.json",
		"Extension",
	));

	assert!(Has("Require/Binaries.json", "Require"));

	assert!(Has(
		"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs",
		"VSCodeSchema"
	));

	assert!(Has(
		"Element/Rest/Configuration/Source/Fact/Scan/Collect.rs",
		"Service"
	));

	assert!(Has(
		"Element/Rest/Configuration/Source/Fact/Manifest.rs",
		"RouteShell"
	));

	assert!(
		Rest::Fact::Family::Of_Section(
			"Target/Knowledge.redb#Contract.Service"
		)
		.iter()
		.any(|Each| Each.Name == "Service")
	);

	assert!(
		Rest::Fact::Family::Of_Section("Upstream.Contribution")
			.iter()
			.any(|Each| Each.Name == "Contribution")
	);

	let Fixture = Rest::Fact::Family::Of(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/foo/test/foo.test.ts",
	);

	assert!(
		!Fixture.iter().any(|Each| Each.Name == "Service"),
		"{:?}",
		Fixture.iter().map(|Each| Each.Name).collect::<Vec<_>>()
	);

	let Selector =
		vec![String::from("Target/Knowledge.redb#Upstream.Contribution")];

	let Query = Impact::Query(&Root, &Selector).expect("selector impact");

	assert!(Query.Fact_Families.iter().any(|Each| Each == "Contribution"));

	assert!(
		Query
			.Producers
			.iter()
			.any(|Each| Each == "Rest.Fact.Upstream.Contribution"),
		"{:?}",
		Query.Producers
	);

	assert!(Query.Artifacts.iter().any(|Each| {
		Each == "Element/Mountain/Configuration/Generated/ConfigurationModel.rs"
	}));

	assert!(Query.Stages.iter().any(|Each| Each == "rest-inspect-fact"));

	Assert_Equivalent(&Root, &Selector, &Query);

	let Output = vec![String::from(
		"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs",
	)];

	let Output_Query = Impact::Query(&Root, &Output).expect("output impact");

	assert!(
		Output_Query.Fact_Families.iter().any(|Each| Each == "VSCodeSchema")
	);

	assert!(
		Output_Query
			.Producers
			.iter()
			.any(|Each| Each == "Rest.Fact.Upstream.VSCodeSchema"),
		"{:?}",
		Output_Query.Producers
	);

	assert!(
		Output_Query
			.Producers
			.iter()
			.any(|Each| Each == "Mountain.Consumer.RestVSCodeFacts"),
		"{:?}",
		Output_Query.Producers
	);

	Assert_Equivalent(&Root, &Output, &Output_Query);
}

#[test]
fn impact_graph_closure_terminates_on_cycles_and_is_deterministic() {
	let Rows = vec![
		Graph::Row {
			From_Kind: Graph::Node_Kind::Producer,

			From: String::from("A"),

			Relation: Graph::Relation::Produces,

			To_Kind: Graph::Node_Kind::Artifact,

			To: String::from("O1"),
		},
		Graph::Row {
			From_Kind: Graph::Node_Kind::Artifact,

			From: String::from("O1"),

			Relation: Graph::Relation::Consumes,

			To_Kind: Graph::Node_Kind::Producer,

			To: String::from("B"),
		},
		Graph::Row {
			From_Kind: Graph::Node_Kind::Producer,

			From: String::from("B"),

			Relation: Graph::Relation::Produces,

			To_Kind: Graph::Node_Kind::Artifact,

			To: String::from("O2"),
		},
		Graph::Row {
			From_Kind: Graph::Node_Kind::Artifact,

			From: String::from("O2"),

			Relation: Graph::Relation::Consumes,

			To_Kind: Graph::Node_Kind::Producer,

			To: String::from("A"),
		},
		Graph::Row {
			From_Kind: Graph::Node_Kind::Producer,

			From: String::from("B"),

			Relation: Graph::Relation::Produces,

			To_Kind: Graph::Node_Kind::Artifact,

			To: String::from("O3"),
		},
		Graph::Row {
			From_Kind: Graph::Node_Kind::Artifact,

			From: String::from("O3"),

			Relation: Graph::Relation::Consumes,

			To_Kind: Graph::Node_Kind::Producer,

			To: String::from("C"),
		},
	];

	let Synthetic = Graph::Graph::From_Rows(Rows);

	let First = Synthetic.Producer_Closure(&[String::from("A")]);

	let Second = Synthetic.Producer_Closure(&[String::from("A")]);

	assert_eq!(First, Second);

	assert_eq!(
		First,

		vec![String::from("A"), String::from("B"), String::from("C")]
	);

	let Bytes = Persist::Encode(&Synthetic);

	let Decoded = Persist::Decode(&Bytes).expect("decode synthetic graph");

	assert_eq!(Decoded, Synthetic);

	assert!(Persist::Decode(&Bytes[..Bytes.len() - 1]).is_err());

	let mut Extra = Bytes.clone();

	Extra.push(0);

	assert!(Persist::Decode(&Extra).is_err());

	assert!(Persist::Decode(b"nope").is_err());
}

#[test]
fn impact_handles_rename_both_sides_and_empty_changes() {

	let Root = Root();

	let Empty = Impact::Query(&Root, &[]).expect("empty query");

	assert_eq!(Empty.Mode, Select::Mode::Unchanged);

	assert_eq!(Empty.Plan.Mode, Select::Mode::Unchanged);

	assert!(!Empty.Full_Fallback);

	assert!(Empty.Fact_Families.is_empty());

	assert!(Empty.Producers.is_empty());

	assert!(Empty.Validators.is_empty());

	assert!(Empty.Stages.is_empty());

	let Parsed = Select::Parse_Porcelain(
		"R  Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts -> Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol2.ts",
	);

	assert_eq!(Parsed.len(), 2);

	let Query = Impact::Query(&Root, &Parsed).expect("rename impact");

	let mut Sorted = Parsed.clone();

	Sorted.sort();

	assert_eq!(Query.Changed, Sorted);

	assert!(Query.Fact_Families.iter().any(|Each| Each == "VSCodeSchema"));

	assert!(Query.Fact_Families.iter().any(|Each| Each == "Service"));

	assert!(
		Query.Producers.iter().any(|Each| Each == "Maintain.Codegen.Protocol")
	);

	Assert_Equivalent(&Root, &Parsed, &Query);

	assert!(
		Rest::Fact::Family::Of(&Parsed[0])
			.iter()
			.any(|Each| Each.Name == "VSCodeSchema")
	);

	assert!(
		Rest::Fact::Family::Of(&Parsed[1])
			.iter()
			.any(|Each| Each.Name == "Service")
	);

	let Source = vec![String::from(
		"Element/Rest/Configuration/Source/Fact/Scan/Collect.rs",
	)];

	let Source_Query = Impact::Query(&Root, &Source).expect("source impact");

	assert!(Source_Query.Fact_Families.iter().any(|Each| Each == "Service"));

	assert!(
		Source_Query
			.Producers
			.iter()
			.any(|Each| Each == "Maintain.Codegen.Services")
	);

	assert!(Source_Query.Stages.iter().any(|Each| Each == "rest-inspect-fact"));

	Assert_Equivalent(&Root, &Source, &Source_Query);
}

#[test]
fn impact_shards_map_file_owner_generator_and_section() {

	assert_eq!(
		Shards::Of_Section("Contract.Service"),

		vec![String::from("Contract")]
	);

	assert_eq!(
		Shards::Of_Section("Target/Knowledge.redb#Upstream.Contribution"),

		vec![String::from("Upstream")]
	);

	assert_eq!(
		Shards::Of_Section("DerivedGenerationRegistry"),

		vec![String::from("Derived")]
	);

	let File = Shards::Of_File(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
	);

	assert!(File.iter().any(|Each| Each == "Upstream"), "{:?}", File);

	assert!(File.iter().any(|Each| Each == "Contract"), "{:?}", File);

	let Source = Shards::Of_File(
		"Element/Rest/Configuration/Source/Fact/Scan/Collect.rs",
	);

	assert!(Source.iter().any(|Each| Each == "Contract"), "{:?}", Source);

	let Generator = Shards::Of_Generator("Maintain.Codegen.Protocol");

	assert!(Generator.iter().any(|Each| Each == "Upstream"), "{:?}", Generator);

	assert!(Generator.iter().any(|Each| Each == "Derived"), "{:?}", Generator);

	let Owner = Shards::Of_Owner("Maintain");

	let All: Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| Each.Name().to_string())
		.collect();

	assert_eq!(Owner, All);

	assert_eq!(Shards::Of_Generator("Maintain.Missing"), Vec::<String>::new());

	assert_eq!(Shards::Of_File(""), Vec::<String>::new());
}

fn Temp(Label: &str) -> TestSupport::Scratch::Temp::Guard {

	static NEXT: AtomicUsize = AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-test-impact-graph",

		&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	);

	std::fs::create_dir_all(Temp.Root.join("Target"))
		.expect("create temporary root");

	Temp
}

#[test]
fn impact_persist_round_trips_compact_rows_and_load_verifies() {

	let _Guard = Serial::Fn();

	let Temp = Temp("persist");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = Root();

	let Built = Impact::Build(&Root).expect("build graph");

	assert!(Built.Len() > 0);

	let Bytes = Persist::Encode(&Built);

	let Decoded = Persist::Decode(&Bytes).expect("decode graph");

	assert_eq!(Decoded, Built);

	let First = Impact::Persist(&Temp.Root).expect("persist graph");

	assert_eq!(First.Rows, Built.Len());

	assert_eq!(First.Graph_Digest.len(), 64);

	assert_eq!(First.Input_Digest.len(), 64);

	let Second = Impact::Persist(&Temp.Root).expect("persist graph again");

	assert_eq!(Second.Input_Digest, First.Input_Digest);

	assert_eq!(Second.Graph_Digest, First.Graph_Digest);

	if First.Recorded {
		assert!(
			Second.Hit,

			"a recorded graph object must hit on the next persist"
		);
	}

	let Loaded = Impact::Load(&Temp.Root).expect("load graph");

	assert_eq!(Loaded, Built);
}

#[test]
fn impact_closure_exposes_cross_shard_and_cross_owner_invalidation() {

	let Root = Root();

	let Changed = vec![String::from(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
	)];

	let Query = Impact::Query(&Root, &Changed).expect("impact query");

	assert!(
		Query.Impact_Owners.iter().any(|Each| Each == "Maintain"),

		"{:?}",

		Query.Impact_Owners
	);

	assert!(
		Query.Impact_Owners.iter().any(|Each| Each == "Rest"),

		"{:?}",

		Query.Impact_Owners
	);

	assert!(!Query.Cross_Shard.is_empty(), "cross-shard edges expected");

	assert!(!Query.Cross_Owner.is_empty(), "cross-owner edges expected");

	for Edge in &Query.Cross_Shard {
		assert_ne!(Edge.From, Edge.To);

		assert!(Query.Shards.contains(&Edge.From), "{:?}", Edge);

		assert!(Query.Shards.contains(&Edge.To), "{:?}", Edge);
	}

	for Edge in &Query.Cross_Owner {
		assert_ne!(Edge.From, Edge.To);

		assert!(Query.Impact_Owners.contains(&Edge.From), "{:?}", Edge);

		assert!(Query.Impact_Owners.contains(&Edge.To), "{:?}", Edge);
	}

	let Closure = Query.Closure();

	assert_eq!(Closure.Owners, Query.Impact_Owners);

	assert_eq!(Closure.Shards, Query.Shards);

	assert_eq!(Closure.Cross_Shard, Query.Cross_Shard);

	let JSON = Query.Closure_JSON();

	assert_eq!(JSON["schema"], "Land.ImpactClosure/1");

	assert_eq!(JSON["fact_families"], serde_json::json!(&Query.Fact_Families));

	assert_eq!(
		JSON["cross_shard"],

		serde_json::json!(
			Query
				.Cross_Shard
				.iter()
				.map(|Each| Each.To_JSON())
				.collect::<Vec<_>>()
		)
	);

	let Reasons = Query.Reasons();

	assert!(
		Reasons.iter().any(|Each| Each.contains("cross-shard invalidation"))
	);

	assert!(
		Reasons.iter().any(|Each| Each.contains("cross-owner invalidation"))
	);

	let Stage_Reasons = Query.Stage_Reasons(
		LibraryMaintain::Build::Pipeline::Stage::RestInspectFact.ID(),
	);

	assert!(
		Stage_Reasons.iter().any(|Each| Each.contains("fact family")),

		"{:?}",

		Stage_Reasons
	);

	let Request =
		Select::Request { Affected: Changed.clone(), ..Default::default() };

	let From_Request =
		Impact::Closure_JSON(&Root, &Request).expect("closure json");

	assert_eq!(From_Request, JSON);

	let From_Plan =
		Impact::Closure_From_Plan(&Root, &Query.Plan).expect("closure plan");

	assert_eq!(From_Plan, JSON);

	let Again = Impact::Query(&Root, &Changed).expect("impact query again");

	assert_eq!(Query, Again);
}

#[test]
fn impact_cross_dependencies_are_deterministic_and_transitive() {

	let Dependencies =
		Impact::Cross::Shard_Dependencies().expect("shard dependencies");

	assert!(!Dependencies.is_empty());

	for Edge in &Dependencies {
		assert_ne!(Edge.From, Edge.To);
	}

	let Again =
		Impact::Cross::Shard_Dependencies().expect("shard dependencies again");

	assert_eq!(Dependencies, Again);

	let Sorted = Dependencies.windows(2).all(|Pair| {
		(Pair[0].From.as_str(), Pair[0].To.as_str())

			<= (Pair[1].From.as_str(), Pair[1].To.as_str())
	});

	assert!(Sorted, "shard dependencies must be sorted");

	let Root = Root();

	let Graph = Impact::Build(&Root).expect("graph");

	let (Shards, Edges) = Impact::Cross::Shard_Invalidation_Of(
		&Graph,

		&[String::from("Contract")],
	);

	assert!(Shards.iter().any(|Each| Each == "Contract"));

	assert!(Edges.iter().any(|Each| Each.From == "Contract"), "{:?}", Edges);

	for Edge in &Edges {
		assert!(Shards.contains(&Edge.From) && Shards.contains(&Edge.To));
	}

	let Owners =
		Impact::Cross::Owner_Dependencies().expect("owner dependencies");

	assert!(!Owners.is_empty());

	let Owners_Again =
		Impact::Cross::Owner_Dependencies().expect("owner dependencies again");

	assert_eq!(Owners, Owners_Again);

	let (Impacted, Owner_Edges) =
		Impact::Cross::Owner_Invalidation_Of(&Graph, &[String::from("Rest")]);

	assert!(Impacted.iter().any(|Each| Each == "Rest"));

	assert!(!Owner_Edges.is_empty(), "Rest fact owner feeds other owners");

	for Edge in &Owner_Edges {
		assert!(Impacted.contains(&Edge.From) && Impacted.contains(&Edge.To));
	}
}

#[test]
fn test_impact_plan_carries_impact_closure() {

	let Root = Root();

	let Request = LibraryMaintain::Test::Impact::Request {
		Affected: vec![String::from(
			"Element/Common/Configuration/Source/Endpoint/Table.rs",
		)],

		..Default::default()
	};

	let Plan = LibraryMaintain::Test::Impact::Build(&Root, &Request)
		.expect("test impact plan");

	assert_eq!(Plan.Impact.Mode, Select::Mode::Selected);

	assert!(
		Plan.Impact
			.Producers
			.iter()
			.any(|Each| Each == "Maintain.Codegen.Endpoint"),

		"{:?}",

		Plan.Impact.Producers
	);

	assert!(
		Plan.Impact.Stages.iter().any(|Each| Each == "codegen"),

		"{:?}",

		Plan.Impact.Stages
	);

	let JSON = Plan.To_JSON();

	assert_eq!(JSON["schema"], "Land.TestImpact/1");

	assert_eq!(JSON["impact"]["schema"], "Land.ImpactClosure/1");

	assert!(JSON["impact"]["fact_families"].is_array());

	assert!(JSON["impact"]["producers"].is_array());

	assert!(JSON["impact"]["reasons"].is_array());

	let Again = LibraryMaintain::Test::Impact::Build(&Root, &Request)
		.expect("test impact plan again");

	assert_eq!(Plan, Again);
}

#[test]
fn impact_stage_selection_and_reasons_use_pipeline_stage_owner() {

	let Root = Root();

	let Request = Select::Request {
		Generators: vec![String::from("Maintain.Codegen.Protocol")],

		..Default::default()
	};

	let Query =
		Impact::Query_Request(&Root, &Request).expect("generator impact");

	for ID in &Query.Stages {
		let Node =
			Stage::From_ID(ID).expect("impact stage must resolve to Stage");

		assert_eq!(Node.ID(), ID);

		assert_eq!(Node.Checkpoint_Key(), ID);
	}

	let Ordered: Vec<String> = Stage::All()
		.iter()
		.map(|Each| Each.ID().to_string())
		.filter(|Each| Query.Stages.contains(Each))
		.collect();

	assert_eq!(Query.Stages, Ordered);

	assert!(Query.Stages.iter().any(|Each| Each == Stage::Codegen.ID()));

	assert!(Query.Stages.iter().any(|Each| Each == Stage::Gate.ID()));

	assert!(
		Query
			.Stage_Reasons(Stage::Codegen.ID())
			.iter()
			.any(|Each| Each.contains("producer"))
	);
}

#[test]
fn impact_closure_json_matches_report_selection_projections() {

	let Root = Root();

	let Request = Select::Request {
		Affected: vec![String::from(
			"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
		)],

		..Default::default()
	};

	let Query = Impact::Query_Request(&Root, &Request).expect("impact query");

	let Closure = Query.Closure();

	let JSON = Closure.To_JSON();

	assert_eq!(JSON, Closure.To_JSON());

	assert_eq!(JSON, Query.Closure_JSON());

	assert_eq!(
		JSON,

		Impact::Closure_JSON(&Root, &Request).expect("closure json")
	);

	assert_eq!(
		JSON,

		Impact::Closure_From_Plan(&Root, &Query.Plan).expect("closure plan")
	);

	assert_eq!(JSON["schema"], "Land.ImpactClosure/1");

	for Key in [
		"artifacts",

		"cross_owner",

		"cross_shard",

		"fact_families",

		"full_fallback",

		"mode",

		"owners",

		"producers",

		"reasons",

		"schema",

		"shards",

		"stages",
	] {
		assert!(JSON.get(Key).is_some(), "closure key {Key} missing");
	}

	let Counts =
		LibraryMaintain::Performance::Metrics::Impact_Selection::From_Closure(
			&Closure,
		);

	assert_eq!(Counts.Owners.Value(), Closure.Owners.len() as u64);

	assert_eq!(
		Counts.Fact_Families.Value(),

		Closure.Fact_Families.len() as u64
	);

	assert_eq!(Counts.Producers.Value(), Closure.Producers.len() as u64);

	assert_eq!(Counts.Artifacts.Value(), Closure.Artifacts.len() as u64);

	assert_eq!(Counts.Stages.Value(), Closure.Stages.len() as u64);

	assert_eq!(Counts.Shards.Value(), Closure.Shards.len() as u64);

	assert_eq!(Counts.Cross_Owner.Value(), Closure.Cross_Owner.len() as u64);

	assert_eq!(Counts.Cross_Shard.Value(), Closure.Cross_Shard.len() as u64);

	assert_eq!(Counts.Reasons.Value(), Closure.Reasons.len() as u64);

	assert_eq!(
		Counts.Total.Value(),

		(Closure.Owners.len()
			+ Closure.Fact_Families.len()
			+ Closure.Producers.len()
			+ Closure.Artifacts.len()
			+ Closure.Stages.len()
			+ Closure.Shards.len()
			+ Closure.Cross_Owner.len()
			+ Closure.Cross_Shard.len()) as u64
	);

	assert_eq!(Counts.Mode, Closure.Mode.Label());

	assert_eq!(Counts.Full_Fallback, Closure.Full_Fallback);

	let Selection =
		LibraryMaintain::Performance::Metrics::Selection::From_Plan(
			&Query.Plan,
		)
		.With_Closure(&Closure);

	let Selection_Impact = Selection.Impact.as_ref().expect("selection impact");

	assert_eq!(
		Selection_Impact.Producers.Value(),

		Closure.Producers.len() as u64
	);

	assert_eq!(Selection_Impact.Total, Counts.Total);

	let Watch_Plan = LibraryMaintain::Build::Watch::Map(
		&Root,

		&LibraryMaintain::Build::Watch::Batch::From_Paths(
			&Root,

			&[String::from("Element/Maintain/Configuration/Source/Gate.rs")],
		),
	)
	.expect("watch plan");

	let Watch_JSON = Watch_Plan.To_JSON();

	assert_eq!(Watch_JSON["impact"]["schema"], "Land.ImpactClosure/1");

	assert_eq!(Watch_JSON["impact"], Watch_Plan.Impact_Closure().To_JSON());

	let Empty = Impact::Closure::Empty(Select::Mode::Full);

	assert_eq!(Empty.To_JSON()["schema"], "Land.ImpactClosure/1");

	assert!(
		Empty.To_JSON()["owners"]
			.as_array()
			.is_some_and(|Each| Each.is_empty())
	);
}

use LibraryMaintain::Build::Pipeline::Stage;

use TestSupport::{Environment, Scratch, Serial};
