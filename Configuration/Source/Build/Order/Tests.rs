//! # Build::Order::Tests: pure graph tests for the build-ordering owner
//!
//! ## Contract
//!
//! - Each test constructs the typed ownership rows directly (no filesystem or
//!   `Target` writes) and checks one ordering, cycle or unowned-artifact rule.
//! - `Stages_Derive_Export_And_Legacy_Order_From_Declarations`: Export/Legacy
//!   stage order comes from declared selectors; Export includes
//!   `extract-facts` (the Rest fact producer-scheduling stage) and `derive`.
//! - `Build_Order_Stage_Ids_Are_Disjoint_From_Pipeline_Stage_Ids`: Order's
//!   procedure stage namespace never resolves through
//!   `Build::Pipeline::Stage::From_ID`, and semantic `facts` stays owned by
//!   `Build::Pipeline::Stage::Facts`.
//! - `Producer_Stages_Match_Export_Build_Order_Stage_Ids`: producer nodes name
//!   only Export build-order stages.
//! - `Topological_Order_Uses_Priority_Tie_Break_And_Reports_Cycles`: the
//!   shared ordering helper breaks ties by priority then index and reports
//!   cycles.
//! - `Build_Order_Source_Change_Affects_Order_Check_And_Dependents`: a changed
//!   `Build/Order.rs` selects semantic `OrderCheck` plus transitive
//!   dependents, not `RestInspectFact` or Order procedure stage ids.
//!
//! ## Limits
//!
//! - Pure graph tests only; root-level integration is exercised by the build
//!   driver hook and `Ownership::Tests`.

fn Producer_Row(
	ID:&str,

	Owner:&str,

	Inputs:&[&str],

	Outputs:&[&str],
) -> Producer {

	Producer {
		ID:ID.to_string(),

		Kind:String::from("Generator"),

		Owner:Owner.to_string(),

		Crate:format!("Library{Owner}"),

		Producer:String::from("Test Producer"),

		Source:String::from("Element/Maintain/Configuration/Source/Test.rs"),

		Version:String::from("1"),

		Schema:String::from("Land.Test/1"),

		Certificate:String::new(),

		Gate:String::from("Test"),

		Regen:String::from("test"),

		Policy:String::from("CheckedIn"),

		Inputs:Inputs.iter().map(|Each| Each.to_string()).collect(),

		Outputs:Outputs.iter().map(|Each| Each.to_string()).collect(),
	}
}

fn Artifact_Row(Path:&str, Declared:bool) -> Artifact {

	Artifact {
		Path:Path.to_string(),

		Kind:String::from(if Declared { "File" } else { "Unowned" }),

		Owner:String::new(),

		Crate:String::new(),

		Host:String::from("Sky"),

		Producer:String::new(),

		Consumers:Vec::new(),

		Storage:String::from("CheckedIn"),

		Format:String::from("TypedTypeScript"),

		Freshness:String::from("none"),

		Certificate:String::new(),

		Gate:String::new(),

		Declared,

		Exists:true,
	}
}

fn Map_Of(Producers:Vec<Producer>, Artifacts:Vec<Artifact>) -> Map {

	Map {
		Schema:String::from("Land.Ownership/1"),

		Generator:String::from("Test Ownership"),

		Producers,

		Artifacts,

		Findings:Vec::new(),
	}
}

#[test]
fn Stages_Derive_Export_And_Legacy_Order_From_Declarations() {

	let Legacy = Stages(Pipeline::Legacy, None).unwrap();

	let Legacy_IDs:Vec<&str> =
		Legacy.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(Legacy_IDs, vec!["prepare", "execute", "size", "package"]);

	assert_eq!(Legacy[1].Depends_On, vec![String::from("prepare")]);

	assert_eq!(Legacy[2].Depends_On, vec![String::from("execute")]);

	assert_eq!(Legacy[3].Depends_On, vec![String::from("execute")]);

	let Export = Stages(Pipeline::Export, None).unwrap();

	let Export_IDs:Vec<&str> =
		Export.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(
		Export_IDs,

		vec![
			"resolve", "extract-facts", "derive", "compile", "stage", "build",

			"package", "verify", "settle",
		]
	);

	assert!(Export.iter().find(|Each| Each.ID == "resolve").unwrap().Read_Only);

	assert!(
		!Export.iter().find(|Each| Each.ID == "compile").unwrap().Read_Only
	);
}

#[test]
fn Build_Orders_Producers_By_Declared_Inputs_And_Aggregates() {

	let Map = Map_Of(
		vec![
			Producer_Row(
				"B",

				"Maintain",

				&["Element/Sky/Source/Generated/X.ts"],

				&["Element/Sky/Source/Generated/Y.ts"],
			),

			Producer_Row(
				"A",

				"Maintain",

				&["Element/Maintain/Configuration/Source/Registry.rs"],

				&["Element/Sky/Source/Generated/X.ts"],
			),

			Producer_Row(
				"Maintain.Provenance",

				"Maintain",

				&[
					"Element/Maintain/Configuration/Source/Registry.rs",

					"Element/Maintain/Configuration/Source/Provenance",
				],

				&[],
			),
		],

		Vec::new(),
	);

	let Graph = Build_From(&Map).unwrap();

	assert!(Graph.Findings.iter().all(|Each| !Each.Blocking));

	let Rank_A = Graph.Rank_Of("A").unwrap();

	let Rank_B = Graph.Rank_Of("B").unwrap();

	let Rank_P = Graph.Rank_Of("Maintain.Provenance").unwrap();

	assert!(Rank_A < Rank_B);

	assert!(Rank_B < Rank_P);

	let Preferred:Vec<String> = ["B", "A", "Maintain.Provenance"]
		.iter()
		.map(|Each| Each.to_string())
		.collect();

	assert_eq!(
		Sort_Producers(&Graph, &Preferred),

		vec![
			String::from("A"),

			String::from("B"),

			String::from("Maintain.Provenance"),
		]
	);
}

#[test]
fn Build_Maps_Facts_And_Derive_Producers_To_Stages() {

	let Map = Map_Of(
		vec![
			Producer_Row(
				"Rest.Fact.TauriConfig",

				"Rest",

				&["Element/Mountain/tauri.conf.json"],

				&["Target/Knowledge.redb"],
			),

			Producer_Row(
				"Maintain.Codegen.Product",

				"Maintain",

				&["Element/Sky/Public/product.json"],

				&["Element/Sky/Public/product.json"],
			),
		],

		Vec::new(),
	);

	let Graph = Build_From(&Map).unwrap();

	let Export = Graph.Stage_Order(Pipeline::Export);

	let Facts = Export.iter().find(|Each| Each.ID == "extract-facts").unwrap();

	let Derive = Export.iter().find(|Each| Each.ID == "derive").unwrap();

	assert!(Facts.Producers.iter().any(|Each| Each == "Rest.Fact.TauriConfig"));

	assert!(
		Derive.Producers.iter().any(|Each| Each == "Maintain.Codegen.Product")
	);
}

#[test]
fn Check_Refuses_Producer_Cycle() {

	let Map = Map_Of(
		vec![
			Producer_Row(
				"Maintain.Test.A",

				"Maintain",

				&["Element/Sky/Source/Generated/B.ts"],

				&["Element/Sky/Source/Generated/A.ts"],
			),

			Producer_Row(
				"Maintain.Test.B",

				"Maintain",

				&["Element/Sky/Source/Generated/A.ts"],

				&["Element/Sky/Source/Generated/B.ts"],
			),
		],

		Vec::new(),
	);

	assert!(Build_From(&Map).unwrap().Findings.iter().any(|Each| {
		Each.Kind == Finding_Cycle && Each.Blocking && Each.Layer == "Producer"
	}));

	let Error = Check_Map(&Map).unwrap_err();

	assert!(Error.contains("cycle"), "{Error}");
}

#[test]
fn Redb_Row_Kind_Outputs_Do_Not_Satisfy_Whole_Store_Inputs() {

	let Map = Map_Of(
		vec![
			Producer_Row(
				"Maintain.Test.EffectClaims",

				"Maintain",

				&["Target/Knowledge.redb"],

				&[
				],
			),

			Producer_Row(
				"Maintain.Test.Implementation",

				"Maintain",

				&[
					"Target/Knowledge.redb",
				],

				&["Target/Knowledge.redb#DerivedImplementationState"],
			),
		],

		Vec::new(),
	);

	let Graph = Build_From(&Map).unwrap();

	assert!(
		!Graph.Findings.iter().any(|Each| Each.Kind == Finding_Cycle),

		"derived row output must not satisfy a whole-store input: {:?}",

		Graph.Findings
	);

	let Order = Graph.Producer_Order();

	let Effect = Order
		.iter()
		.position(|Each| Each == "Maintain.Test.EffectClaims")
		.unwrap();

	let Implementation = Order
		.iter()
		.position(|Each| Each == "Maintain.Test.Implementation")
		.unwrap();

	assert!(Effect < Implementation, "{Order:?}");
}

#[test]
fn Redb_Row_Kind_Inputs_Match_Same_Kind_And_Whole_Store_Producers() {

	let Map = Map_Of(
		vec![
			Producer_Row(
				"Maintain.Test.Facts",

				"Rest",

				&["Element/Sky/Public/product.json"],

				&["Target/Knowledge.redb"],
			),

			Producer_Row(
				"Maintain.Test.Protocol",

				"Maintain",

				&["Target/Knowledge.redb#Upstream.VSCodeProtocol"],

				&["Target/Knowledge.redb#DerivedMainThreadProtocol"],
			),

			Producer_Row(
				"Maintain.Test.Adapters",

				"Maintain",

				&[
					"Target/Knowledge.redb#Upstream.VSCodeProtocol",

					"Target/Knowledge.redb#DerivedMainThreadProtocol",
				],

				&[
					"Element/Cocoon/Source/Protocol/Generated/ReverseAdapters.ts",
				],
			),
		],

		Vec::new(),
	);

	let Graph = Build_From(&Map).unwrap();

	assert!(
		!Graph.Findings.iter().any(|Each| Each.Kind == Finding_Cycle),

		"row-kind inputs must resolve to their owners: {:?}",

		Graph.Findings
	);

	let Order = Graph.Producer_Order();

	let Facts =
		Order.iter().position(|Each| Each == "Maintain.Test.Facts").unwrap();

	let Protocol =
		Order.iter().position(|Each| Each == "Maintain.Test.Protocol").unwrap();

	let Adapters =
		Order.iter().position(|Each| Each == "Maintain.Test.Adapters").unwrap();

	assert!(Facts < Protocol && Protocol < Adapters, "{Order:?}");
}

#[test]
fn Check_Refuses_Unowned_Generated_Input() {

	let Map = Map_Of(
		vec![Producer_Row(
			"Maintain.Test.Writer",

			"Maintain",

			&["Element/Sky/Source/Generated/Unowned.ts"],

			&["Element/Sky/Source/Generated/Owned.ts"],
		)],

		Vec::new(),
	);

	assert!(Build_From(&Map).unwrap().Findings.iter().any(|Each| {
		Each.Kind == Finding_Unowned_Artifact
			&& Each.Blocking
			&& Each.Subject == "Maintain.Test.Writer"
	}));

	let Error = Check_Map(&Map).unwrap_err();

	assert!(Error.contains("UnownedArtifact"), "{Error}");

	assert!(
		Error.contains("Element/Sky/Source/Generated/Unowned.ts"),

		"{Error}"
	);
}

#[test]
fn Check_Blocks_Unowned_Legacy_Input_After_Ratchet_Burndown() {

	let Path = "Element/Rest/Generated/Fact/manifest.json";

	let Map = Map_Of(
		vec![Producer_Row("Maintain.RestFacts", "Maintain", &[Path], &[])],

		vec![Artifact_Row(Path, false)],
	);

	let Graph = Build_From(&Map).unwrap();

	assert!(Graph.Findings.iter().any(|Each| {
		Each.Kind == Finding_Unowned_Artifact && Each.Blocking
	}));

	assert!(!Graph.Accepts());

	assert!(Check_Map(&Map).is_err());
}

#[test]
fn Allowlisted_Duplicate_Producer_Read_Write_Path_Does_Not_Cycle() {

	let Path = "Element/Synthetic/Shared.json";

	let Allowlist = vec![String::from(Path)];

	let Map = Map_Of(
		vec![
			Producer_Row(
				"Maintain.Test.Identity",

				"Maintain",

				&[Path, "Element/Sky/Public/product.json"],

				&[Path, "Element/Common/TypeScript/Generated/BuildInfo.ts"],
			),

			Producer_Row(
				"Maintain.Test.Tauri",

				"Maintain",

				&[Path, "Element/Mountain/Cargo.toml"],

				&[Path, "Element/Sky/Target/Static/Application"],
			),
		],

		Vec::new(),
	);

	let Graph = Build_From_Overlaps(&Map, &Allowlist).unwrap();

	assert!(
		!Graph.Findings.iter().any(|Each| Each.Kind == Finding_Cycle),

		"allowlisted duplicate-producer read-write path must not create a cycle: {:?}",

		Graph.Findings
	);

	assert!(Graph.Accepts());

	for ID in ["Maintain.Test.Identity", "Maintain.Test.Tauri"] {
		let Node = Graph.Producers.iter().find(|Each| Each.ID == ID).unwrap();

		assert!(Node.Depends_On.is_empty(), "{ID}: {:?}", Node.Depends_On);
	}

	assert!(
		!Graph.Dependencies.iter().any(|Each| {
			(Each.From == "Maintain.Test.Identity"
				&& Each.To == "Maintain.Test.Tauri")

				|| (Each.From == "Maintain.Test.Tauri"
					&& Each.To == "Maintain.Test.Identity")
		}),

		"{:?}",

		Graph.Dependencies
	);
}

#[test]
fn Reader_Of_Allowlisted_Output_Keeps_Producer_Dependency() {

	let Path = "Element/Synthetic/Shared.json";

	let Allowlist = vec![String::from(Path)];

	let Map = Map_Of(
		vec![
			Producer_Row(
				"Maintain.Test.Identity",

				"Maintain",

				&[Path],

				&[Path, "Element/Common/TypeScript/Generated/BuildInfo.ts"],
			),

			Producer_Row(
				"Maintain.Test.Tauri",

				"Maintain",

				&[Path],

				&[Path, "Element/Sky/Target/Static/Application"],
			),

			Producer_Row(
				"Maintain.Test.Reader",

				"Maintain",

				&[Path],

				&["Element/Mountain/Configuration/Generated/Reader.rs"],
			),
		],

		Vec::new(),
	);

	let Graph = Build_From_Overlaps(&Map, &Allowlist).unwrap();

	assert!(
		!Graph.Findings.iter().any(|Each| Each.Kind == Finding_Cycle),

		"{:?}",

		Graph.Findings
	);

	let Reader = Graph
		.Producers
		.iter()
		.find(|Each| Each.ID == "Maintain.Test.Reader")
		.unwrap();

	assert!(
		Reader.Depends_On.contains(&String::from("Maintain.Test.Identity"))
	);

	assert!(Reader.Depends_On.contains(&String::from("Maintain.Test.Tauri")));
}

#[test]
fn Non_Allowlisted_Duplicate_Producer_Read_Write_Path_Still_Cycles() {

	let Path = "Element/Sky/Source/Generated/Shared.ts";

	let Map = Map_Of(
		vec![
			Producer_Row("Maintain.Test.A", "Maintain", &[Path], &[Path]),

			Producer_Row("Maintain.Test.B", "Maintain", &[Path], &[Path]),
		],

		Vec::new(),
	);

	let Graph = Build_From(&Map).unwrap();

	assert!(Graph.Findings.iter().any(|Each| {
		Each.Kind == Finding_Cycle && Each.Blocking && Each.Layer == "Producer"
	}));

	assert!(Check_Map(&Map).is_err());
}

#[test]
fn Duplicate_Producers_Of_Tauri_Config_Are_Refused() {

	let Path = "Element/Mountain/tauri.conf.json";

	let Map = Map_Of(
		vec![
			Producer_Row(
				"Maintain.Test.Identity",

				"Maintain",

				&[Path, "Element/Sky/Public/product.json"],

				&[Path, "Element/Common/TypeScript/Generated/BuildInfo.ts"],
			),

			Producer_Row(
				"Maintain.Test.Tauri",

				"Maintain",

				&[Path, "Element/Mountain/Cargo.toml"],

				&[Path, "Element/Sky/Target/Static/Application"],
			),
		],

		Vec::new(),
	);

	let Graph = Build_From(&Map).unwrap();

	assert!(
		Graph.Findings.iter().any(|Each| {
			Each.Kind == Finding_Cycle
				&& Each.Blocking
				&& Each.Layer == "Producer"
		}),

		"two producers of the tracked Tauri config must be refused: {:?}",

		Graph.Findings
	);

	assert!(!Graph.Accepts());

	assert!(Check_Map(&Map).is_err());
}

#[test]
fn Build_Order_Stage_Ids_Are_Disjoint_From_Pipeline_Stage_Ids() {

	let Pipeline_Stages = crate::Build::Pipeline::Stage::All();

	for Procedure in Pipeline::All() {
		let Stages = Stages(Procedure, None).unwrap();

		assert!(!Stages.is_empty());

		for Stage in &Stages {
			assert!(
				crate::Build::Pipeline::Stage::From_ID(&Stage.ID).is_none(),

				"build-order stage {} must not resolve as a semantic pipeline stage id",

				Stage.ID
			);

			assert!(
				!Pipeline_Stages.iter().any(|Each| Each.ID() == Stage.ID.as_str()),

				"build-order stage {} must not equal a semantic pipeline stage id",

				Stage.ID
			);
		}
	}

	assert_eq!(crate::Build::Pipeline::Stage::Facts.ID(), "facts");

	assert_eq!(
		crate::Build::Pipeline::Stage::From_ID("facts"),

		Some(crate::Build::Pipeline::Stage::Facts)
	);

	assert_eq!(
		crate::Build::Pipeline::Stage::From_ID("extract-facts"),

		None
	);

	assert!(Stages(Pipeline::Export, None)
		.unwrap()
		.iter()
		.any(|Each| Each.ID == "extract-facts"));
}

#[test]
fn Producer_Stages_Match_Export_Build_Order_Stage_Ids() {

	let Map = Map_Of(
		vec![
			Producer_Row(
				"Rest.Fact.Test",

				"Rest",

				&["Element/Sky/Public/product.json"],

				&["Target/Knowledge.redb"],
			),

			Producer_Row(
				"Maintain.Codegen.Test",

				"Maintain",

				&["Element/Sky/Public/product.json"],

				&["Element/Sky/Public/product.json"],
			),
		],

		Vec::new(),
	);

	let Graph = Build_From(&Map).unwrap();

	let Export = Graph.Stage_Order(Pipeline::Export);

	let IDs:Vec<&str> = Export.iter().map(|Each| Each.ID.as_str()).collect();

	for Node in &Graph.Producers {
		assert!(
			IDs.contains(&Node.Stage.as_str()),

			"producer {} stage {} must be an Export build-order stage",

			Node.ID,

			Node.Stage
		);
	}

	let Rest = Graph
		.Producers
		.iter()
		.find(|Each| Each.ID == "Rest.Fact.Test")
		.unwrap();

	assert_eq!(Rest.Stage, "extract-facts");

	let Derive = Graph
		.Producers
		.iter()
		.find(|Each| Each.ID == "Maintain.Codegen.Test")
		.unwrap();

	assert_eq!(Derive.Stage, "derive");
}

#[test]
fn Topological_Order_Uses_Priority_Tie_Break_And_Reports_Cycles() {

	let (Ordered, Cyclic) =
		super::Topological_Order(&[vec![], vec![0], vec![]], &[2, 1, 0]);

	assert_eq!(Ordered, vec![2, 0, 1]);

	assert!(Cyclic.is_empty());

	let (Ordered, Cyclic) =
		super::Topological_Order(&[vec![1], vec![0]], &[0, 1]);

	assert!(Ordered.is_empty());

	assert_eq!(Cyclic, vec![0, 1]);
}

#[test]
fn Build_Order_Source_Change_Affects_Order_Check_And_Dependents() {

	let Affected = crate::Build::Pipeline::Affected(
		std::path::Path::new("."),

		&[String::from("Element/Maintain/Configuration/Source/Build/Order.rs")],
	)
	.expect("affected order check");

	assert!(Affected.contains(&crate::Build::Pipeline::Stage::OrderCheck));

	assert!(Affected.contains(&crate::Build::Pipeline::Stage::Facts));

	assert!(!Affected.contains(&crate::Build::Pipeline::Stage::RestInspectFact));

	assert_eq!(
		crate::Build::Pipeline::Stage::From_ID("extract-facts"),

		None
	);

	for (Index, Node) in Affected.iter().enumerate() {
		for Dep in Node.Dependencies() {
			if let Some(At) = Affected.iter().position(|Each| Each == Dep) {
				assert!(At < Index, "{} must precede {}", Dep.ID(), Node.ID());
			}
		}
	}
}

use super::*;

use crate::Ownership::Model::{
	Artifact,
	Map,
	Producer,
};
