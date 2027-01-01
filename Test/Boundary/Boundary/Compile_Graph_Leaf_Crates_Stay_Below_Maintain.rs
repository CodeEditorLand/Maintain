//! # Test::Boundary::Boundary::Compile_Graph_Leaf_Crates_Stay_Below_Maintain: leaf crates stay below Maintain with acyclic edges and isolated heavy dependencies.

/// Every Maintain leaf crate stays below Maintain, the leaf dependency graph is
/// acyclic, heavy dependencies live in their leaf owners, and Implementation
/// no longer depends on Codegen.
#[test]
fn Compile_Graph_Leaf_Crates_Stay_Below_Maintain() {

	let Root = crate::Support::Land_Root::Fn();

	let Maintain = Root.join("Element/Maintain");

	let Leaves = [
		"Boundary",

		"BuildArgument",

		"BuildEnvironment",

		"BuildError",

		"BuildFallback",

		"BuildManifest",

		"BuildTarget",

		"BuildVariable",

		"Census",

		"CLIEliminate",

		"CodegenContract",

		"CodegenDTO",

		"CodegenDTOModel",

		"CodegenDiagnosticRegistry",

		"CodegenDirectoryFence",

		"CodegenEndpoint",

		"CodegenEngine",

		"CodegenEnvironmentDescriptor",

		"CodegenEnvironmentRegistry",

		"CodegenIdentity",

		"CodegenLanguageFeatureSurface",

		"CodegenMainThreadProtocol",

		"CodegenObjectOwnership",

		"CodegenOutput",

		"CodegenPathLayout",

		"CodegenProduct",

		"CodegenProtocol",

		"CodegenReverse",

		"CodegenServices",

		"CodegenSkyBridgeAdapters",

		"CodegenTransport",

		"CodegenSync",

		"CodegenTier",

		"CodegenTransport",

		"CodegenTerminalRegistry",

		"CodegenURISchemeRegistry",

		"CodegenValueConverters",

		"Compile",

		"ConfigurationCore",

		"DecisionPolicy",

		"Dependency",

		"Derive",

		"DeriveChannel",

		"DeriveDiscard",

		"DeriveDTO",

		"DeriveEditor",

		"DeriveFactKeys",

		"DeriveHandler",

		"DeriveImplementation",

		"DeriveReverse",

		"DeriveRun",

		"DeriveRuntime",

		"DeriveSkyChannel",

		"DeriveTrack",

		"DeriveTransport",

		"DocumentationCore",

		"Facts",

		"FeatureCore",

		"Fixture",

		"Format",

		"Generator",

		"GeneratorRegistry",

		"Grammar",

		"Icon",

		"Implementation",

		"Intake",

		"Knowledge",

		"KnowledgeCore",

		"LanguageAssociations",

		"AssetTables",

		"ContributionGraph",

		"VerificationMatrix",

		"FeatureMatrix",

		"WorkspaceTopology",

		"MaintainDeclaration",

		"Manifest",

		"Manual",

		"Mine",

		"Oracle",

		"PerformanceCore",

		"PerformanceDocumentation",

		"Plan",

		"Query",

		"Receipt",

		"Reconcile",

		"Release",

		"Repository",

		"Resolve",

		"RunArgument",

		"RunConfig",

		"RunError",

		"RunFallback",

		"RunLog",

		"RunMerge",

		"RunProfile",

		"RunProfileModel",

		"RunRender",

		"RunResolve",

		"RunSwitch",

		"RunVariable",

		"RunWatcher",

		"RunWorkbench",

		"Runtime",

		"Scenario",

		"Serve",

		"ServiceGraph",

		"StateAuthority",

		"TelemetryStack",

		"TemplateCore",

		"ToolsCore",

		"Transfer",

		"ValidateModel",

		"Verify",

		"Viewer",

		"Watch",
	];

	let Root_Manifest = std::fs::read_to_string(Root.join("Cargo.toml"))
		.expect("read root manifest");

	let Maintain_Manifest =
		std::fs::read_to_string(Maintain.join("Cargo.toml"))
			.expect("read Maintain manifest");

	let Dependencies_Of = |Text:&str| -> Vec<String> {
		let mut Out:Vec<String> = Vec::new();

		let mut In_Dependencies = false;

		for Line in Text.lines() {
			let Trimmed = Line.trim();

			if Trimmed.starts_with('[') {
				In_Dependencies = Trimmed.ends_with("dependencies]");

				continue;
			}

			if !In_Dependencies
				|| Trimmed.is_empty()

				|| Trimmed.starts_with('#')

			{
				continue;
			}

			if let Some((Key, _)) = Trimmed.split_once('=') {
				Out.push(Key.trim().to_string());
			}
		}

		Out
	};

	let mut Edges:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Leaf in Leaves {
		let Manifest_Path = Maintain.join(Leaf).join("Cargo.toml");

		let Manifest =
			std::fs::read_to_string(&Manifest_Path).unwrap_or_else(|Why| {
				panic!("read {}: {Why}", Manifest_Path.display())
			});

		let Dependencies = Dependencies_Of(&Manifest);

		assert!(
			!Dependencies.iter().any(|Each| Each == "Maintain"),

			"{Leaf} must not depend on Maintain"
		);

		assert!(
			!Dependencies.iter().any(|Each| Each == "LibraryMaintain"),

			"{Leaf} must not depend on LibraryMaintain"
		);

		assert!(
			Root_Manifest.contains(&format!("\"Element/Maintain/{Leaf}\"")),

			"root workspace members must include {Leaf}"
		);

		if Leaf != "RunRender" {
			assert!(
				Root_Manifest.contains(&format!(
					"{Leaf} = {{ path = \"Element/Maintain/{Leaf}\" }}"
				)),

				"root workspace dependencies must declare {Leaf}"
			);
		}

		if Leaf != "Intake"
			&& Leaf != "DeriveEditor"
			&& Leaf != "CodegenOutput"
			&& Leaf != "RunVariable"
			&& Leaf != "RunRender"
			&& Leaf != "BuildFallback"
			&& Leaf != "BuildVariable"
		{
			assert!(
				Maintain_Manifest.lines().any(|Each| {
					Each.trim_start().starts_with(&format!("{Leaf} = "))
				}),

				"Maintain must declare the {Leaf} leaf dependency"
			);
		}

		for File in Rust_Files(&Maintain.join(Leaf)) {
			let Text =
				std::fs::read_to_string(&File).expect("read leaf source");

			for (Index, Line) in Text.lines().enumerate() {
				if Line.trim_start().starts_with("//") {
					continue;
				}

				assert!(
					!Line.contains("LibraryMaintain")
						&& !Line.contains("::Maintain::"),

					"{}:{}: leaf source must not reference Maintain",

					File.display(),

					Index + 1
				);
			}
		}

		Edges.insert(
			Leaf.to_string(),

			Dependencies
				.into_iter()
				.filter(|Each| Leaves.contains(&Each.as_str()))
				.collect(),
		);
	}

	let mut Visiting:Vec<String> = Vec::new();

	let mut Done:BBTreeSet<String> = BBTreeSet::new();

	for Leaf in Leaves {
		assert!(
			Acyclic(Leaf, &Edges, &mut Visiting, &mut Done),

			"leaf dependency graph must be acyclic at {Leaf}"
		);
	}

	for (Leaf, Needle) in [
		("Repository", "git2 ="),

		("Format", "syntax ="),

		("Format", "prun ="),

		("Icon", "resvg ="),

		("Icon", "image ="),

		("Scenario", "reqwest ="),

		("Scenario", "tokio-tungstenite ="),

		("Scenario", "futures-util ="),

		("Query", "salsa ="),

		("Query", "git2 ="),

		("Query", "Intake ="),

		("Oracle", "git2 ="),

		("DeriveEditor", "Syntactic ="),

		("DeriveReverse", "regex ="),

		("DeriveRun", "syntax ="),

		("DeriveDTO", "walkdir ="),

		("CodegenDTO", "syn ="),

		("CodegenDTO", "quote ="),

		("CodegenDTO", "CodegenContract ="),

		("CodegenDTO", "CodegenDTOModel ="),

		("CodegenContract", "CodegenDTOModel ="),

		("CodegenTier", "FeatureCore ="),

		("CodegenTransport", "DeriveTransport ="),

		("CodegenIdentity", "chrono ="),

		("CodegenReverse", "DeriveReverse ="),

		("DeriveSkyChannel", "syn ="),

		("DeriveHandler", "syn ="),

		("Boundary", "toml ="),

		("Fixture", "Syntactic ="),

		("Manifest", "Generator ="),

		("StateAuthority", "CodegenServices ="),

		("Transfer", "prun ="),

		("Viewer", "topcoat ="),

		("Watch", "Rest ="),

		("ToolsCore", "Syntactic ="),

		("ToolsCore", "toml ="),

		("ToolsCore", "ValidateModel ="),

		("ConfigurationCore", "Lexeme ="),

		("ConfigurationCore", "bbtree ="),

		("ConfigurationCore", "clap ="),

		("ConfigurationCore", "serde ="),

		("PerformanceCore", "Common ="),

		("PerformanceCore", "Hosted ="),

		("PerformanceCore", "bbtree ="),

		("PerformanceCore", "serde ="),

		("PerformanceCore", "serde_json ="),

		("Census", "Hosted ="),

		("Census", "Lexeme ="),

		("Census", "Runtime ="),

		("Census", "Spatial ="),

		("CLIEliminate", "Eliminate ="),

		("CLIEliminate", "Evidential ="),

		("CLIEliminate", "Format ="),

		("CLIEliminate", "Generator ="),

		("CLIEliminate", "Hosted ="),

		("CLIEliminate", "Lexeme ="),

		("CLIEliminate", "Runtime ="),

		("CLIEliminate", "clap ="),

		("CLIEliminate", "globset ="),

		("MaintainDeclaration", "Composite ="),

		("MaintainDeclaration", "Compositional ="),

		("MaintainDeclaration", "Store ="),

		("DocumentationCore", "Generator ="),

		("DocumentationCore", "Hosted ="),

		("DocumentationCore", "clap ="),

		("RunArgument", "ConfigurationCore ="),

		("RunArgument", "RunFallback ="),

		("RunArgument", "RunVariable ="),

		("RunArgument", "clap ="),

		("RunConfig", "RunArgument ="),

		("RunConfig", "RunFallback ="),

		("RunConfig", "RunWorkbench ="),

		("RunConfig", "bbtree ="),

		("RunConfig", "serde ="),

		("RunError", "serde_json ="),

		("RunError", "thiserror ="),

		("RunSwitch", "RunFallback ="),

		("RunRender", "bbtree ="),

		("RunWorkbench", "bbtree ="),

		("RunMerge", "Lexeme ="),

("RunMerge", "RunWorkbench ="),

		("RunMerge", "bbtree ="),

		("RunProfile", "Hosted ="),

("RunProfile", "Lexeme ="),

		("RunProfile", "RunError ="),

		("RunProfile", "RunFallback ="),

		("RunProfile", "RunProfileModel ="),

		("RunProfile", "bbtree ="),

		("RunProfile", "serde_json ="),

		("RunProfileModel", "RunFallback ="),

		("RunProfileModel", "bbtree ="),

		("RunProfileModel", "serde ="),

		("RunResolve", "BuildTarget ="),

		("RunResolve", "Common ="),

		("RunResolve", "Hosted ="),

		("RunResolve", "RunError ="),

		("RunResolve", "RunFallback ="),

		("RunResolve", "RunProfileModel ="),

		("RunResolve", "RunWorkbench ="),

		("RunResolve", "Runtime ="),

		("RunResolve", "bbtree ="),

		("RunLog", "Evidential ="),

		("RunLog", "Runtime ="),

		("RunLog", "colored ="),

		("RunWatcher", "Evidential ="),

		("RunWatcher", "Hosted ="),

		("RunWatcher", "RunError ="),

		("RunWatcher", "Runtime ="),

		("RunSwitch", "bbtree ="),

		("LanguageAssociations", "Hosted ="),

		("LanguageAssociations", "Store ="),

		("LanguageAssociations", "bbtree ="),

		("LanguageAssociations", "serde ="),

		("LanguageAssociations", "serde_json ="),

		("AssetTables", "Common ="),

		("AssetTables", "Hosted ="),

		("AssetTables", "Icon ="),

		("AssetTables", "Store ="),

		("AssetTables", "bbtree ="),

		("AssetTables", "serde ="),

		("AssetTables", "serde_json ="),

		("ContributionGraph", "Common ="),

		("ContributionGraph", "Generator ="),

		("ContributionGraph", "Hosted ="),

		("ContributionGraph", "Store ="),

		("ContributionGraph", "serde ="),

		("ContributionGraph", "serde_json ="),

		("VerificationMatrix", "GeneratorRegistry ="),

		("VerificationMatrix", "bbtree ="),

		("VerificationMatrix", "serde ="),

		("VerificationMatrix", "serde_json ="),

		("FeatureMatrix", "Common ="),

		("FeatureMatrix", "Hosted ="),

		("FeatureMatrix", "Store ="),

		("FeatureMatrix", "bbtree ="),

		("FeatureMatrix", "serde_json ="),

		("FeatureMatrix", "toml ="),

		("WorkspaceTopology", "Hosted ="),

		("WorkspaceTopology", "bbtree ="),

		("WorkspaceTopology", "serde_json ="),

		("WorkspaceTopology", "toml ="),

		("BuildTarget", "Hosted ="),

		("BuildEnvironment", "Common ="),

		("BuildEnvironment", "Evidential ="),

		("BuildEnvironment", "Runtime ="),

		("BuildEnvironment", "bbtree ="),

		("BuildManifest", "serde ="),

		("BuildError", "json5 ="),

		("BuildError", "plist ="),

		("BuildError", "serde_json ="),

		("BuildError", "thiserror ="),

		("BuildError", "toml ="),

		("BuildError", "toml_edit ="),

		("BuildArgument", "BuildEnvironment ="),

		("BuildArgument", "BuildFallback ="),

		("BuildArgument", "BuildVariable ="),

		("BuildArgument", "clap ="),

		("Facts", "Generator ="),

		("Facts", "tokio ="),

		("Manual", "topcoat ="),

		("Manual", "Icon ="),

		("Icon", "bbtree ="),

		("Reconcile", "Plan ="),

		("Reconcile", "Receipt ="),

		("PerformanceDocumentation", "serde ="),

		("TemplateCore", "topcoat ="),

		("TemplateCore", "toml_edit ="),

		("KnowledgeCore", "redb ="),

		("KnowledgeCore", "Kernel ="),

		("Dependency", "toml ="),

		("ServiceGraph", "syn ="),

		("ServiceGraph", "Syntactic ="),

		("ServiceGraph", "CodegenServices ="),

		("ValidateModel", "Syntactic ="),

		("ValidateModel", "syn ="),
	] {
		let Manifest =
			std::fs::read_to_string(Maintain.join(Leaf).join("Cargo.toml"))
				.expect("read leaf manifest");

		assert!(
			Manifest.lines().any(|Each| Each.trim_start().starts_with(Needle)),

			"{Leaf} must own {Needle}"
		);
	}

	for Forbidden in [
		"git2 =",

		"syntax =",

		"reqwest =",

		"tokio-tungstenite =",

		"futures-util =",

		"image =",

		"resvg =",

		"roxmltree =",

		"icns =",

		"ico =",

		"salsa =",

		"Intake =",

		"Codegen =",
	] {
		assert!(
			!Maintain_Manifest
				.lines()
				.any(|Each| Each.trim_start().starts_with(Forbidden)),

			"Maintain must not declare {Forbidden}"
		);
	}

	let Implementation_Manifest =
		std::fs::read_to_string(Maintain.join("Implementation/Cargo.toml"))
			.expect("read Implementation manifest");

	assert!(
		!Dependencies_Of(&Implementation_Manifest)
			.iter()
			.any(|Each| Each.starts_with("Codegen") || Each == "Derive"),

		"Implementation must not depend on Codegen* or the base Derive crate"
	);

	for Required in [
		"DeriveSkyChannel",

		"DeriveDTO",

		"DeriveReverse",

		"DeriveTransport",

		"DeriveImplementation",
	] {
		assert!(
			Dependencies_Of(&Implementation_Manifest)
				.iter()
				.any(|Each| Each == Required),

			"Implementation must declare {Required}"
		);
	}

	let Implementation_Source = std::fs::read_to_string(
		Maintain.join("Implementation/Source/Implementation/Derive/Fn.rs"),
	)
	.expect("read Implementation derive");

	assert!(
		Implementation_Source.contains("::DeriveSkyChannel::SkyChannel::Rows::Fn"),

		"Implementation reads the Derive SkyChannel rows owner"
	);

	assert!(
		!Implementation_Source.contains("Codegen::Sync::Registry::SkyChannel"),

		"Implementation must not reach into Codegen for SkyChannel rows"
	);

	let Generator_Source =
		std::fs::read_to_string(Maintain.join("Generator/Source/Library.rs"))
			.expect("read Generator library");

	assert!(
		!Generator_Source.contains("pub mod Registry;"),

		"Generator must not compile the generation-registry data tables"
	);

	assert!(
		!Maintain.join("Generator/Source/Registry.rs").exists(),

		"the moved Generator Registry data file must not remain"
	);

	let GeneratorRegistry_Manifest = std::fs::read_to_string(
		Maintain.join("GeneratorRegistry/Cargo.toml"),
	)
	.expect("read GeneratorRegistry manifest");

	assert!(
		Dependencies_Of(&GeneratorRegistry_Manifest).is_empty(),

		"GeneratorRegistry must declare no crate dependency"
	);

	assert!(
		!Dependencies_Of(&GeneratorRegistry_Manifest)
			.iter()
			.any(|Each| Each == "Generator" || Each == "Maintain"),

		"GeneratorRegistry must not depend on Generator or Maintain"
	);

	let GeneratorRegistry_Source = std::fs::read_to_string(
		Maintain.join("GeneratorRegistry/Source/Library.rs"),
	)
	.expect("read GeneratorRegistry data tables");

	assert!(
		GeneratorRegistry_Source.contains("pub fn Generators()")
			&& GeneratorRegistry_Source.contains("pub fn Derivations()")
			&& GeneratorRegistry_Source.contains("pub fn Owners()"),

		"GeneratorRegistry owns the committed generation-registry tables"
	);

	assert!(
		!Maintain.join("Codegen").exists(),

		"the retired Codegen leaf crate directory must not remain"
	);

	assert!(
		!Maintain.join("CodegenGenerator").exists(),

		"the retired CodegenGenerator crate directory must not remain"
	);

	let Synthetic =
		"[dependencies]\nMaintain = { workspace = true }\nCodegenContract = { workspace = true }\n";

	let Parsed = Dependencies_Of(Synthetic);

	assert!(Parsed.iter().any(|Each| Each == "Maintain"));

	assert!(Parsed.iter().any(|Each| Each == "CodegenContract"));

	let DTOModel_Dependencies = Dependencies_Of(
		&std::fs::read_to_string(Maintain.join("CodegenDTOModel/Cargo.toml"))
			.expect("read CodegenDTOModel manifest"),
	);

	assert!(
		!DTOModel_Dependencies.iter().any(|Each| {
			Each.starts_with("Codegen")

				|| Each.starts_with("Derive")

				|| Each == "Maintain"
				|| Each == "LibraryMaintain"
		}),

		"CodegenDTOModel must be a lower leaf owning shared DTO metadata"
	);

	let Contract_Dependencies = Dependencies_Of(
		&std::fs::read_to_string(Maintain.join("CodegenContract/Cargo.toml"))
			.expect("read CodegenContract manifest"),
	);

	assert!(
		Contract_Dependencies.iter().any(|Each| Each == "CodegenDTOModel"),

		"CodegenContract must read shared DTO domain metadata from CodegenDTOModel"
	);

	assert!(
		!Contract_Dependencies.iter().any(|Each| {
			Each == "CodegenDTO" || Each == "DeriveDTO"
		}),

		"CodegenContract must not depend on CodegenDTO or DeriveDTO"
	);

	let DTO_Dependencies = Dependencies_Of(
		&std::fs::read_to_string(Maintain.join("CodegenDTO/Cargo.toml"))
			.expect("read CodegenDTO manifest"),
	);

	assert!(
		DTO_Dependencies.iter().any(|Each| Each == "CodegenContract")
			&& DTO_Dependencies.iter().any(|Each| Each == "CodegenDTOModel"),

		"CodegenDTO must depend downward on CodegenContract and CodegenDTOModel"
	);
}

/// Whether the leaf edge graph reaches no cycle from one node.
fn Acyclic(
	Node:&str,

	Edges:&BBTreeMap<String, Vec<String>>,

	Visiting:&mut Vec<String>,

	Done:&mut BBTreeSet<String>,
) -> bool {

	if Done.contains(Node) {
		return true;
	}

	if Visiting.iter().any(|Each| Each.as_str() == Node) {
		return false;
	}

	Visiting.push(Node.to_string());

	for Next in Edges.get(Node).into_iter().flatten() {
		if !Acyclic(Next, Edges, Visiting, Done) {
			return false;
		}
	}

	Visiting.pop();

	Done.insert(Node.to_string());

	true
}

/// Every Rust file under one leaf crate.
fn Rust_Files(Directory:&Path) -> Vec<PathBuf> {

	let mut Out:Vec<PathBuf> = Vec::new();

	let mut Stack:Vec<PathBuf> = vec![Directory.to_path_buf()];

	while let Some(At) = Stack.pop() {
		let Entries = match std::fs::read_dir(&At) {
			Ok(Entries) => Entries,

			Err(_) => continue,
		};

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Path.is_dir() {
				if !matches!(
					Path.file_name().and_then(|Each| Each.to_str()),

					Some(
						"Target"
							| "target"
							| "node_modules"
							| ".git"
							| "Documentation"
					)
				) {
					Stack.push(Path);
				}
			} else if Path.extension().and_then(|Each| Each.to_str())

				== Some("rs")

			{
				Out.push(Path);
			}
		}
	}

	Out
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
