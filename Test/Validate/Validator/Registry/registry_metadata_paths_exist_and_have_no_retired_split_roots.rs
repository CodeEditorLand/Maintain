//! # Test::Validate::Validator::Registry::registry_metadata_paths_exist_and_have_no_retired_split_roots: Registry metadata paths exist and have no retired split roots.

/// Registry metadata paths exist and have no retired split roots.
#[test]
fn registry_metadata_paths_exist_and_have_no_retired_split_roots() {
	const Retired: &[&str] = &[
		"Element/Maintain/Codegen/Source/",
		"Element/Maintain/CodegenGenerator/",
		"Element/Maintain/Generator/Source/Registry",
		"Element/Maintain/CodegenProduct/Source/ProductIdentity.ts",
		"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/",
		"Element/Maintain/CodegenContract/Source/Generator",
		"Element/Maintain/CodegenContract/Source/Derivation",
		"Element/Maintain/CodegenOutput/Source/Output/Tier",
		"Element/Maintain/CodegenOutput/Source/Output/Transport",
		"Element/Maintain/CodegenOutput/Source/Tier.ts",
		"Element/Maintain/Configuration/Source/Boundary",
		"Element/Maintain/Configuration/Source/Container",
		"Element/Maintain/Configuration/Source/DecisionPolicy",
		"Element/Maintain/Configuration/Source/Dependency",
		"Element/Maintain/Configuration/Source/Fixture",
		"Element/Maintain/Configuration/Source/Manifest",
		"Element/Maintain/Configuration/Source/Mine",
		"Element/Maintain/Configuration/Source/Plan",
		"Element/Maintain/Configuration/Source/Receipt",
		"Element/Maintain/Configuration/Source/Reconcile",
		"Element/Maintain/Configuration/Source/Resolve",
		"Element/Maintain/Configuration/Source/Serve",
		"Element/Maintain/Configuration/Source/ServiceGraph",
		"Element/Maintain/Configuration/Source/StateAuthority",
		"Element/Maintain/Configuration/Source/Transfer",
		"Element/Maintain/Configuration/Source/Verify",
		"Element/Maintain/Configuration/Source/Viewer",
		"Element/Maintain/Configuration/Source/Watch",
		"Element/Maintain/Configuration/Source/Format",
		"Element/Maintain/Configuration/Source/Query",
		"Element/Maintain/Configuration/Source/Release",
		"Element/Maintain/Configuration/Source/Repository",
		"Element/Maintain/Configuration/Source/Derive",
		"Element/Maintain/Configuration/Source/PerformanceMetrics",
		"Element/Maintain/Configuration/Source/Knowledge/Ask",
		"Element/Maintain/Configuration/Source/Knowledge/Claim",
		"Element/Maintain/Configuration/Source/Knowledge/Cycle",
		"Element/Maintain/Configuration/Source/Knowledge/Dispatch",
		"Element/Maintain/Configuration/Source/Knowledge/Duplicate",
		"Element/Maintain/Configuration/Source/Knowledge/Flow",
		"Element/Maintain/Configuration/Source/Knowledge/Ingest",
		"Element/Maintain/Configuration/Source/Knowledge/Publish",
		"Element/Maintain/Configuration/Source/Knowledge/Reconcile",
		"Element/Maintain/Configuration/Source/Knowledge/Round",
		"Element/Maintain/Configuration/Source/Knowledge/Store",
		"Element/Maintain/Configuration/Source/Template/Stage",
		"Element/Maintain/Configuration/Source/Template/CargoConfig",
		"Element/Maintain/Configuration/Source/Template/TsconfigCheck",
		"Element/Maintain/Configuration/Source/Template/NPMrc",
		"Element/Maintain/Configuration/Source/Template/Index",
		"Element/Maintain/Configuration/Source/Template/Render",
		"Element/Maintain/Configuration/Source/Template/Model",
		"Element/Maintain/Configuration/Source/Performance/Metrics/Documentation",
		"Element/Maintain/Configuration/Source/Manual/JSON",
		"Element/Maintain/Configuration/Source/Manual/Lexeme",
		"Element/Maintain/Configuration/Source/Manual/Model",
		"Element/Maintain/Configuration/Source/Manual/Pages",
		"Element/Maintain/Configuration/Source/Manual/Paths",
		"Element/Maintain/Configuration/Source/Manual/Render",
		"Element/Maintain/Configuration/Source/Manual/Text",
		"Element/Maintain/Configuration/Source/Manual/Write",
		"Element/Maintain/Configuration/Source/Facts",
		"Element/Maintain/Configuration/Source/Tools/BuildConfig",
		"Element/Maintain/Configuration/Source/Tools/CoverageMatrix",
		"Element/Maintain/Configuration/Source/Tools/NLS",
		"Element/Maintain/Configuration/Source/Tools/PruneIncremental",
		"Element/Maintain/Configuration/Source/Tools/TauriConfig",
		"Element/Maintain/Configuration/Source/Tools/TauriGlobalAPI",
		"Element/Maintain/Configuration/Source/Tools/TauriScripts",
		"Element/Maintain/Configuration/Source/Configuration/Binary",
		"Element/Maintain/Configuration/Source/Configuration/CLI",
		"Element/Maintain/Configuration/Source/Configuration/Environment",
		"Element/Maintain/Configuration/Source/Configuration/Feature",
		"Element/Maintain/Configuration/Source/Configuration/Output",
		"Element/Maintain/Configuration/Source/Configuration/Parse",
		"Element/Maintain/Configuration/Source/Configuration/Template",
		"Element/Maintain/Configuration/Source/Performance/Catalog",
		"Element/Maintain/Configuration/Source/Performance/Contract",
		"Element/Maintain/Configuration/Source/Performance/Evaluate",
		"Element/Maintain/Configuration/Source/Performance/Model",
		"Element/Maintain/Configuration/Source/Performance/Store",
		"Element/Maintain/Configuration/Source/Census",
		"Element/Maintain/Configuration/Source/CLI/Eliminate",
		"Element/Maintain/Configuration/Source/Adapter",
		"Element/Maintain/Configuration/Source/Assembly",
		"Element/Maintain/Configuration/Source/Uses",
		"Element/Maintain/Configuration/Source/Documentation/Active",
		"Element/Maintain/Configuration/Source/Documentation/Header",
		"Element/Maintain/Configuration/Source/Documentation/Policy",
		"Element/Maintain/Configuration/Source/Documentation/Scope",
		"Element/Maintain/Configuration/Source/Documentation/Tree",
		"Element/Maintain/Configuration/Source/Documentation/Verb",
		"Element/Maintain/Configuration/Source/Documentation/_headers",
		"Element/Maintain/Configuration/Source/Run/Values/Fallback",
		"Element/Maintain/Configuration/Source/Run/Setup/Argument/Variable",
		"Element/Maintain/Configuration/Source/Run/Setup/Argument",
		"Element/Maintain/Configuration/Source/Run/Values/Environment/Switch",
		"Element/Maintain/Configuration/Source/Run/Entry/Error",
		"Element/Maintain/Configuration/Source/Run/Values/Environment/Render",
		"Element/Maintain/Configuration/Source/Run/Values/Environment/Merge/Workbench",
		"Element/Maintain/Configuration/Source/Run/Values/Environment/Merge/Filter",
		"Element/Maintain/Configuration/Source/Run/Values/Environment/Merge/Validate",
		"Element/Maintain/Configuration/Source/Run/Setup/Profile/Model",
		"Element/Maintain/Configuration/Source/Run/Setup/Config",
		"Element/Maintain/Configuration/Source/Run/Setup/Profile",
		"Element/Maintain/Configuration/Source/Run/Values",
		"Element/Maintain/Configuration/Source/Run/Lifecycle/Log",
		"Element/Maintain/Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher",
		"Element/Maintain/Configuration/Source/Build/Contract/Argument/Variable",
		"Element/Maintain/Configuration/Source/Build/Contract/Fallback",
		"Element/Maintain/Configuration/Source/Build/Contract/Target",
		"Element/Maintain/Configuration/Source/Build/Contract/Environment",
		"Element/Maintain/Configuration/Source/Build/Contract/Manifest",
		"Element/Maintain/Configuration/Source/Build/Contract/Error",
		"Element/Maintain/Configuration/Source/Build/Contract/Argument",
		"Element/Maintain/Configuration/Source/Knowledge/Workaround",
		"Element/Maintain/Configuration/Source/Validate/Report",
		"Element/Maintain/Configuration/Source/Validate/Options",
		"Element/Maintain/Configuration/Source/Validate/Repository",
		"Element/Maintain/Configuration/Source/Validate/Parse",
		"Element/Maintain/Configuration/Source/LanguageAssociations/Model",
		"Element/Maintain/Configuration/Source/LanguageAssociations/Compute",
		"Element/Maintain/Configuration/Source/LanguageAssociations/Facts",
		"Element/Maintain/Configuration/Source/AssetTables/Model",
		"Element/Maintain/Configuration/Source/AssetTables/Compute",
		"Element/Maintain/Configuration/Source/AssetTables/Facts",
		"Element/Maintain/Configuration/Source/ContributionGraph/Model",
		"Element/Maintain/Configuration/Source/ContributionGraph/Facts",
		"Element/Maintain/Configuration/Source/VerificationMatrix/Model",
		"Element/Maintain/Configuration/Source/VerificationMatrix/Render",
		"Element/Maintain/Configuration/Source/VerificationMatrix/Evaluate",
		"Element/Maintain/Configuration/Source/VerificationMatrix/Registry",
		"Element/Maintain/Configuration/Source/FeatureMatrix/Contract",
		"Element/Maintain/Configuration/Source/FeatureMatrix/Cargo",
		"Element/Maintain/Configuration/Source/FeatureMatrix/Facts",
		"Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology",
	];

	let Is_Retired =
		|Path: &str| Retired.iter().any(|Prefix| Path.starts_with(*Prefix));

	assert!(Is_Retired("Element/Maintain/CodegenGenerator/Source/Foo.rs"));

	assert!(Is_Retired(
		"Element/Maintain/CodegenContract/Source/Generator/DTO/Fn.rs"
	));

	assert!(Is_Retired("Element/Maintain/CodegenOutput/Source/Output/Tier.rs"));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Dependency/Drift.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/ServiceGraph/Check.rs"
	));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Derive/Foo.rs"));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/PerformanceMetrics/Metrics.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Template/Stage/Fn.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Template/Render.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Performance/Metrics/Documentation.rs"
	));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Manual.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/Configuration/Source/Manual/Catalog.rs"
	));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Manual/Run.rs"));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Manual/Pages.rs"
	));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Facts.rs"));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Facts/Proactor.rs"
	));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Tools/NLS.rs"));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Tools/BuildConfig/Tests.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Configuration/Binary/Sign/Windows.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Configuration/Parse/KeyValue.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Configuration/Output/Format/Display.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Performance/Catalog.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Performance/Model.rs"
	));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Census/Walk.rs"));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/CLI/Eliminate/Process/Run.rs"
	));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Assembly.rs"));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Documentation/Policy.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Values/Fallback/Switch.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Setup/Argument/Variable/DirEnvironmentVariable.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Setup/Argument.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Values/Environment/Switch/Apply.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Entry/Error.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Values/Environment/Render/Format.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Values/Environment/Merge/Workbench/Names.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Values/Environment/Merge/Validate.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Setup/Profile/Model/Entry.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Setup/Config/New.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Setup/Profile/Resolve/Load.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Values/Environment/Merge/Resolve.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Lifecycle/Log/Line/Start.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher/Changed.rs"
	));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Watch/Skip.rs"));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Build/Contract/Argument/Variable/Build/CompilerEnvironmentVariable.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Build/Contract/Fallback/Name.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Build/Contract/Target/Detect.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Build/Contract/Environment/Plist.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Build/Contract/Manifest.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Build/Contract/Error.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Build/Contract/Argument.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Knowledge/Ask/Fn.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Knowledge/Publish.rs"
	));

	assert!(!Is_Retired("Element/Maintain/KnowledgeCore/Source/Ask.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/Configuration/Source/Knowledge/Pages"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Validate/Report"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/LanguageAssociations/Model.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/LanguageAssociations/Compute.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/LanguageAssociations/Facts.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/AssetTables/Model.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/AssetTables/Compute.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/AssetTables/Facts.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/ContributionGraph/Model.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/ContributionGraph/Facts.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/VerificationMatrix/Model.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/VerificationMatrix/Render.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/VerificationMatrix/Evaluate.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/VerificationMatrix/Registry.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/FeatureMatrix/Contract.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/FeatureMatrix/Cargo.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/FeatureMatrix/Facts.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology/Model.rs"
	));

	assert!(Is_Retired(
		"Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology.rs"
	));

	assert!(!Is_Retired(
		"Element/Maintain/CodegenIdentity/Source/ProductIdentity.ts"
	));

	assert!(!Is_Retired("Element/Maintain/CodegenProduct/Source/Product.rs"));

	assert!(!Is_Retired("Element/Maintain/CodegenDTO/Source/Generator/DTO.rs"));

	assert!(!Is_Retired("Element/Maintain/CodegenTier/Source/Tier.rs"));

	assert!(!Is_Retired("Element/Maintain/Dependency/Source/Drift.rs"));

	assert!(!Is_Retired("Element/Maintain/ServiceGraph/Source/Check.rs"));

	assert!(!Is_Retired("Element/Maintain/ValidateModel/Source/Report.rs"));

	assert!(!Is_Retired("Element/Maintain/CodegenDTOModel/Source/Model.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/CodegenTransport/Source/Output/Transport.rs"
	));

	assert!(!Is_Retired("Element/Maintain/DeriveDTO/Source/DTO.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/DeriveTransport/Source/Transport.rs"
	));

	assert!(!Is_Retired(
		"Element/Maintain/DeriveSkyChannel/Source/SkyChannel.rs"
	));

	assert!(!Is_Retired("Element/Maintain/DeriveHandler/Source/Handler.rs"));

	assert!(!Is_Retired("Element/Maintain/FeatureCore/Source/Registry.rs"));

	assert!(!Is_Retired("Element/Maintain/Generator/Source/Provenance.rs"));

	assert!(!Is_Retired("Element/Maintain/Boundary/Source/Check.rs"));

	assert!(!Is_Retired("Element/Maintain/Manifest/Source/Cargo.rs"));

	assert!(!Is_Retired("Element/Maintain/Scenario/Source/Cache.rs"));

	assert!(!Is_Retired("Element/Maintain/DecisionPolicy/Source/Gate.rs"));

	assert!(!Is_Retired("Element/Maintain/Grammar/Source/Template.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Registry.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Ownership"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Template"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Configuration"));

	assert!(!Is_Retired(
		"Element/Maintain/Configuration/Source/Validate/Registry.rs"
	));

	assert!(!Is_Retired(
		"Element/Maintain/Configuration/Source/Knowledge/Placement"
	));

	assert!(!Is_Retired("Element/Maintain/TemplateCore/Source/Render.rs"));

	assert!(!Is_Retired("Element/Maintain/TemplateCore/Source/Stage.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/PerformanceDocumentation/Source/Library.rs"
	));

	assert!(!Is_Retired(
		"Element/Maintain/Configuration/Source/Template/Registry.rs"
	));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Template/Docs"));

	assert!(!Is_Retired(
		"Element/Maintain/Configuration/Source/Template/Profiles"
	));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Template/Run"));

	assert!(!Is_Retired(
		"Element/Maintain/Configuration/Source/Performance/Metrics/Certificate.rs"
	));

	assert!(!Is_Retired("Element/Maintain/Manual/Source/Pages.rs"));

	assert!(!Is_Retired("Element/Maintain/Facts/Source/Proactor.rs"));

	assert!(!Is_Retired("Element/Maintain/ToolsCore/Source/NLS.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/ConfigurationCore/Source/Binary/Sign/Windows.rs"
	));

	assert!(!Is_Retired("Element/Maintain/PerformanceCore/Source/Catalog.rs"));

	assert!(!Is_Retired("Element/Maintain/Census/Source/Walk.rs"));

	assert!(!Is_Retired("Element/Maintain/CLIEliminate/Source/Process/Run.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/MaintainDeclaration/Source/Assembly.rs"
	));

	assert!(!Is_Retired("Element/Maintain/DocumentationCore/Source/Policy.rs"));

	assert!(!Is_Retired("Element/Maintain/RunFallback/Source/Switch.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/RunVariable/Source/DirEnvironmentVariable.rs"
	));

	assert!(!Is_Retired("Element/Maintain/RunArgument/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/RunSwitch/Source/Apply.rs"));

	assert!(!Is_Retired("Element/Maintain/RunError/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/RunRender/Source/Format.rs"));

	assert!(!Is_Retired("Element/Maintain/RunWorkbench/Source/Names.rs"));

	assert!(!Is_Retired("Element/Maintain/RunMerge/Source/Validate.rs"));

	assert!(!Is_Retired("Element/Maintain/RunProfileModel/Source/Entry.rs"));

	assert!(!Is_Retired("Element/Maintain/RunConfig/Source/New.rs"));

	assert!(!Is_Retired("Element/Maintain/RunProfile/Source/Resolve/Load.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/LanguageAssociations/Source/Model.rs"
	));

	assert!(!Is_Retired(
		"Element/Maintain/LanguageAssociations/Source/Compute.rs"
	));

	assert!(!Is_Retired(
		"Element/Maintain/LanguageAssociations/Source/Facts.rs"
	));

	assert!(!Is_Retired("Element/Maintain/AssetTables/Source/Model.rs"));

	assert!(!Is_Retired("Element/Maintain/AssetTables/Source/Compute.rs"));

	assert!(!Is_Retired("Element/Maintain/AssetTables/Source/Facts.rs"));

	assert!(!Is_Retired("Element/Maintain/ContributionGraph/Source/Model.rs"));

	assert!(!Is_Retired("Element/Maintain/ContributionGraph/Source/Facts.rs"));

	assert!(!Is_Retired("Element/Maintain/VerificationMatrix/Source/Model.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/VerificationMatrix/Source/Render.rs"
	));

	assert!(!Is_Retired(
		"Element/Maintain/VerificationMatrix/Source/Evaluate.rs"
	));

	assert!(!Is_Retired(
		"Element/Maintain/VerificationMatrix/Source/Registry.rs"
	));

	assert!(!Is_Retired("Element/Maintain/FeatureMatrix/Source/Contract.rs"));

	assert!(!Is_Retired("Element/Maintain/FeatureMatrix/Source/Cargo.rs"));

	assert!(!Is_Retired("Element/Maintain/FeatureMatrix/Source/Facts.rs"));

	assert!(!Is_Retired("Element/Maintain/WorkspaceTopology/Source/Model.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/WorkspaceTopology/Source/Library.rs"
	));

	assert!(!Is_Retired("Element/Maintain/RunResolve/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/RunLog/Source/Line/Start.rs"));

	assert!(!Is_Retired("Element/Maintain/RunWatcher/Source/Changed.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/BuildVariable/Source/Build/CompilerEnvironmentVariable.rs"
	));

	assert!(!Is_Retired("Element/Maintain/BuildFallback/Source/Name.rs"));

	assert!(!Is_Retired("Element/Maintain/BuildTarget/Source/Detect.rs"));

	assert!(!Is_Retired("Element/Maintain/BuildEnvironment/Source/Plist.rs"));

	assert!(!Is_Retired("Element/Maintain/BuildManifest/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/BuildError/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/BuildArgument/Source/Library.rs"));

	assert!(!Is_Retired(
		"Element/Maintain/Configuration/Source/Performance/Metrics.rs"
	));

	assert!(!Is_Retired(
		"Element/Maintain/Configuration/Source/Performance/Gate.rs"
	));

	assert!(!Is_Retired(
		"Element/Maintain/Configuration/Source/Configuration/Profile.rs"
	));

	assert!(!Is_Retired(
		"Element/Maintain/Configuration/Source/Configuration/Workbench.rs"
	));

	let Root = Root();

	let mut Declared: Vec<(String, String)> = Vec::new();

	let mut Registry_Gate_Refs: Vec<(String, String)> = Vec::new();

	let mut Owner_IDs: Vec<&str> = Vec::new();

	let mut Generator_IDs: Vec<&str> = Vec::new();

	let mut Derivation_IDs: Vec<&str> = Vec::new();

	let mut Artifact_IDs: Vec<&str> = Vec::new();

	let mut Row_IDs: Vec<&str> = Vec::new();

	let mut Generator_Owner_Refs: Vec<(String, String)> = Vec::new();

	let mut Generator_Regens: Vec<(String, String, String)> = Vec::new();

	for Row in ::GeneratorRegistry::Owner::Owners::Fn() {
		Owner_IDs.push(Row.Name);

		Declared.push((format!("owner {}", Row.Name), Row.Root.to_string()));
	}

	for Row in ::GeneratorRegistry::Generator::Generators::Fn() {
		Generator_IDs.push(Row.ID);

		Declared
			.push((format!("generator {}", Row.ID), Row.Source.to_string()));

		Generator_Owner_Refs
			.push((format!("generator {}", Row.ID), Row.Owner.to_string()));

		Generator_Regens.push((
			format!("generator {}", Row.ID),
			Row.Verb.to_string(),
			Row.Regen.to_string(),
		));

		if !Row.Gate.is_empty() {
			Registry_Gate_Refs
				.push((format!("generator {}", Row.ID), Row.Gate.to_string()));
		}

		if !Row.Certificate.is_empty() {
			Declared.push((
				format!("generator {}", Row.ID),
				Row.Certificate.to_string(),
			));
		}

		for Path in Row.Inputs.iter().chain(Row.Outputs.iter()) {
			Declared
				.push((format!("generator {}", Row.ID), (*Path).to_string()));
		}
	}

	for Row in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		Derivation_IDs.push(Row.ID);

		Declared.push((
			format!("derivation {}", Row.ID),
			Row.Ledger.Source.to_string(),
		));

		if !Row.Ledger.Gate.is_empty() {
			Registry_Gate_Refs.push((
				format!("derivation {}", Row.ID),
				Row.Ledger.Gate.to_string(),
			));
		}

		if !Row.Ledger.Certificate.is_empty() {
			Declared.push((
				format!("derivation {}", Row.ID),
				Row.Ledger.Certificate.to_string(),
			));
		}

		for Path in Row.Ledger.Inputs.iter().chain(Row.Ledger.Outputs.iter()) {
			Declared
				.push((format!("derivation {}", Row.ID), (*Path).to_string()));
		}
	}

	for Row in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		Artifact_IDs.push(Row.Ledger.ID);

		Declared.push((
			format!("artifact {}", Row.Ledger.ID),
			Row.Ledger.Source.to_string(),
		));

		if !Row.Ledger.Gate.is_empty() {
			Registry_Gate_Refs.push((
				format!("artifact {}", Row.Ledger.ID),
				Row.Ledger.Gate.to_string(),
			));
		}

		if !Row.Ledger.Certificate.is_empty() {
			Declared.push((
				format!("artifact {}", Row.Ledger.ID),
				Row.Ledger.Certificate.to_string(),
			));
		}

		for Path in Row.Ledger.Inputs.iter().chain(Row.Ledger.Outputs.iter()) {
			Declared.push((
				format!("artifact {}", Row.Ledger.ID),
				(*Path).to_string(),
			));
		}
	}

	let mut Registered_Sources: Vec<&str> = Vec::new();

	for Row in ::GeneratorRegistry::Generator::Generators::Fn() {
		Registered_Sources.push(Row.Source);

		Registered_Sources.extend(Row.Renderers.iter().copied());
	}

	for Row in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		Registered_Sources.push(Row.Ledger.Source);

		Registered_Sources.extend(Row.Ledger.Renderers.iter().copied());
	}

	for Row in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		Registered_Sources.push(Row.Ledger.Source);

		Registered_Sources.extend(Row.Ledger.Renderers.iter().copied());
	}

	assert!(!Registered_Sources.is_empty());

	let mut Unregistered_Emission_Sources: Vec<&str> = Vec::new();

	let mut Exemption_Keys: Vec<String> = Vec::new();

	for Row in ::GeneratorRegistry::Emission::Emission_Exemptions::Fn() {
		Declared.push((
			format!("emission exemption {}", Row.Source),
			Row.Source.to_string(),
		));

		if !Registered_Sources.contains(&Row.Source) {
			Unregistered_Emission_Sources.push(Row.Source);
		}

		Exemption_Keys.push(format!("{}:{}", Row.Source, Row.Pattern.Label()));
	}

	let mut Baseline_Keys: Vec<String> = Vec::new();

	for Row in ::GeneratorRegistry::Emission::Emission_Baselines::Fn() {
		Declared.push((
			format!("emission baseline {}", Row.Source),
			Row.Source.to_string(),
		));

		assert!(
			Row.Count > 0,
			"emission baseline `{}` pattern `{}` must have a positive Count",
			Row.Source,
			Row.Pattern.Label()
		);

		if !Registered_Sources.contains(&Row.Source) {
			Unregistered_Emission_Sources.push(Row.Source);
		}

		Baseline_Keys.push(format!("{}:{}", Row.Source, Row.Pattern.Label()));
	}

	assert!(
		Unregistered_Emission_Sources.is_empty(),
		"emission exemptions/baseline rows must name registered ledger sources: {Unregistered_Emission_Sources:?}"
	);

	let Exemption_Total = Exemption_Keys.len();

	Exemption_Keys.sort();

	Exemption_Keys.dedup();

	assert_eq!(
		Exemption_Keys.len(),
		Exemption_Total,
		"emission exemptions contain duplicate source/pattern rows"
	);

	let Baseline_Total = Baseline_Keys.len();

	Baseline_Keys.sort();

	Baseline_Keys.dedup();

	assert_eq!(
		Baseline_Keys.len(),
		Baseline_Total,
		"emission baseline contains duplicate source/pattern rows"
	);

	let Validator_Names: Vec<&str> =
		LibraryMaintain::Registry::Validators::Fn()
			.iter()
			.map(|Row| Row.Name)
			.collect();

	let Gate_Names: Vec<&str> =
		LibraryMaintain::Registry::Derivation::Gates::Fn()
			.iter()
			.map(|Row| Row.Name)
			.collect();

	let Matrix_Gate_Names: Vec<&str> =
		::VerificationMatrix::Registry::Gate_Inputs()
			.iter()
			.map(|Row| Row.Name)
			.collect();

	assert!(
		!Validator_Names.is_empty()
			&& !Gate_Names.is_empty()
			&& !Matrix_Gate_Names.is_empty()
	);

	let mut Unique_Validators = Validator_Names.clone();

	Unique_Validators.sort();

	Unique_Validators.dedup();

	assert_eq!(
		Unique_Validators.len(),
		Validator_Names.len(),
		"validator names contain duplicates"
	);

	let mut Unique_Gates = Gate_Names.clone();

	Unique_Gates.sort();

	Unique_Gates.dedup();

	assert_eq!(
		Unique_Gates.len(),
		Gate_Names.len(),
		"gate names contain duplicates"
	);

	let mut Unique_Matrix_Gates = Matrix_Gate_Names.clone();

	Unique_Matrix_Gates.sort();

	Unique_Matrix_Gates.dedup();

	assert_eq!(
		Unique_Matrix_Gates.len(),
		Matrix_Gate_Names.len(),
		"matrix gate input names contain duplicates"
	);

	assert!(
		Validator_Names.iter().all(|Name| !Gate_Names.contains(Name)),
		"validator and gate names overlap"
	);

	assert!(
		Gate_Names.iter().all(|Name| !Matrix_Gate_Names.contains(Name)),
		"gate and matrix gate input names overlap"
	);

	assert!(
		Validator_Names.iter().all(|Name| !Matrix_Gate_Names.contains(Name)),
		"validator and matrix gate input names overlap"
	);

	assert!(!Registry_Gate_Refs.is_empty() && !Generator_Owner_Refs.is_empty());

	let Known_Gate_Names: Vec<&str> = Validator_Names
		.iter()
		.chain(Gate_Names.iter())
		.chain(Matrix_Gate_Names.iter())
		.copied()
		.collect();

	let Unknown_Registry_Gates: Vec<String> = Registry_Gate_Refs
		.iter()
		.filter(|(_, Gate)| !Known_Gate_Names.contains(&Gate.as_str()))
		.map(|(Declared_By, Gate)| format!("{Declared_By}: {Gate}"))
		.collect();

	assert!(
		Unknown_Registry_Gates.is_empty(),
		"generator registry rows reference unknown gates/validators: {Unknown_Registry_Gates:?}"
	);

	let Declared_Owner_Names: Vec<&str> =
		::GeneratorRegistry::Owner::Owners::Fn().iter().map(|Row| Row.Name).collect();

	let Unknown_Generator_Owners: Vec<String> = Generator_Owner_Refs
		.iter()
		.filter(|(_, Owner)| !Declared_Owner_Names.contains(&Owner.as_str()))
		.map(|(Declared_By, Owner)| format!("{Declared_By}: {Owner}"))
		.collect();

	assert!(
		Unknown_Generator_Owners.is_empty(),
		"generator rows reference unknown owners: {Unknown_Generator_Owners:?}"
	);

	assert!(!Generator_Regens.is_empty());

	let Invalid_Regens: Vec<String> = Generator_Regens
		.iter()
		.filter(|(_, Verb, Regen)| {
			!Regen.starts_with("cargo run ")
				|| !Regen.contains(" -p Maintain -- ")
				|| (!Verb.is_empty() && !Regen.contains(Verb.as_str()))
		})
		.map(|(ID, Verb, Regen)| format!("{ID}: verb={Verb} regen={Regen}"))
		.collect();

	assert!(
		Invalid_Regens.is_empty(),
		"generator Regen commands must invoke Maintain and match their Verb: {Invalid_Regens:?}"
	);

	let mut Unknown_Gate_Refs: Vec<String> = Vec::new();

	let mut Missing_Test_Names: Vec<String> = Vec::new();

	for Row in ::VerificationMatrix::Registry::Rows() {
		Row_IDs.push(Row.ID);

		Declared
			.push((format!("matrix row {}", Row.ID), Row.Source.to_string()));

		for Each in Row.Structural_Gates {
			match Each.Kind {
				::VerificationMatrix::Model::Gate_Kind::Validator => {
					if !Validator_Names.contains(&Each.Name) {
						Unknown_Gate_Refs.push(format!(
							"{}: validator {}",
							Row.ID, Each.Name
						));
					}
				},

				::VerificationMatrix::Model::Gate_Kind::Gate => {
					if !Gate_Names.contains(&Each.Name)
						&& !Matrix_Gate_Names.contains(&Each.Name)
					{
						Unknown_Gate_Refs
							.push(format!("{}: gate {}", Row.ID, Each.Name));
					}
				},
			}
		}

		for Each in Row.Unit_Tests.iter().chain(Row.Vitest_Tests.iter()) {
			Declared.push((
				format!("matrix row {}", Row.ID),
				Each.Path.to_string(),
			));

			let Test_Text = std::fs::read_to_string(Root.join(Each.Path))
				.unwrap_or_default();

			if !Test_Text.contains(Each.Name) {
				Missing_Test_Names
					.push(format!("{}: {}#{}", Row.ID, Each.Path, Each.Name));
			}
		}

		for Each in Row.Evidence {
			Declared.push((
				format!("matrix row {}", Row.ID),
				Each.Path.to_string(),
			));
		}

		for Each in Row.Packaged_Probes {
			for Evidence in Each.Evidence {
				Declared.push((
					format!("matrix row {}", Row.ID),
					Evidence.Path.to_string(),
				));
			}
		}

		for Each in Row.Negative_Controls {
			if Each.Reference.contains('/') {
				Declared.push((
					format!("matrix row {}", Row.ID),
					Each.Reference.to_string(),
				));
			}
		}
	}

	assert!(
		Unknown_Gate_Refs.is_empty(),
		"verification matrix rows reference unknown validators/gates: {Unknown_Gate_Refs:?}"
	);

	let mut Owner_Inputs: Vec<(String, String)> = Vec::new();

	let mut Digest_Inputs: Vec<(String, String)> = Vec::new();

	for Row in LibraryMaintain::Registry::Validators::Fn() {
		for Input in Row.Inputs {
			if Input.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::File {
				Declared.push((
					format!("validator {}", Row.Name),
					Input.Value.to_string(),
				));
			}

			if Input.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::Owner {
				Owner_Inputs.push((
					format!("validator {}", Row.Name),
					Input.Value.to_string(),
				));
			}

			if Input.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::Digest {
				Digest_Inputs.push((
					format!("validator {}", Row.Name),
					Input.Value.to_string(),
				));
			}
		}
	}

	for Row in LibraryMaintain::Registry::Derivation::Gates::Fn() {
		for Input in Row.Inputs {
			if Input.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::File {
				Declared.push((
					format!("gate {}", Row.Name),
					Input.Value.to_string(),
				));
			}

			if Input.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::Owner {
				Owner_Inputs.push((
					format!("gate {}", Row.Name),
					Input.Value.to_string(),
				));
			}

			if Input.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::Digest {
				Digest_Inputs.push((
					format!("gate {}", Row.Name),
					Input.Value.to_string(),
				));
			}
		}
	}

	for Row in ::VerificationMatrix::Registry::Gate_Inputs() {
		assert!(
			!Row.Inputs.is_empty(),
			"matrix gate {} has no declared inputs",
			Row.Name
		);

		for Input in Row.Inputs {
			if Input.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::File {
				Declared.push((
					format!("matrix gate {}", Row.Name),
					Input.Value.to_string(),
				));
			}

			if Input.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::Owner {
				Owner_Inputs.push((
					format!("matrix gate {}", Row.Name),
					Input.Value.to_string(),
				));
			}

			if Input.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::Digest {
				Digest_Inputs.push((
					format!("matrix gate {}", Row.Name),
					Input.Value.to_string(),
				));
			}
		}
	}

	assert!(
		!Owner_Inputs.is_empty(),
		"validator/gate owner input declarations were not collected"
	);

	let Owner_Names: Vec<&str> =
		::GeneratorRegistry::Owner::Owners::Fn().iter().map(|Row| Row.Name).collect();

	let Unknown_Owners: Vec<String> = Owner_Inputs
		.iter()
		.filter(|(_, Owner)| !Owner_Names.contains(&Owner.as_str()))
		.map(|(Declared_By, Owner)| format!("{Declared_By}: {Owner}"))
		.collect();

	assert!(
		Unknown_Owners.is_empty(),
		"validator/gate owner inputs reference unknown owners: {Unknown_Owners:?}"
	);

	assert!(
		!Digest_Inputs.is_empty(),
		"validator/gate digest input declarations were not collected"
	);

	let Invalid_Digests: Vec<String> = Digest_Inputs
		.iter()
		.filter(|(_, Digest)| {
			!Digest.starts_with("Target/Knowledge.redb#")
				|| Digest
					.split_once('#')
					.map(|(_, Selector)| Selector.is_empty())
					.unwrap_or(true)
		})
		.map(|(Declared_By, Digest)| format!("{Declared_By}: {Digest}"))
		.collect();

	assert!(
		Invalid_Digests.is_empty(),
		"digest inputs must select rows in Target/Knowledge.redb#...: {Invalid_Digests:?}"
	);

	let Has_Duplicates = |IDs: &[&str]| {
		let mut Unique = IDs.to_vec();

		Unique.sort();

		Unique.dedup();

		Unique.len() != IDs.len()
	};

	assert!(
		!Owner_IDs.is_empty() && !Has_Duplicates(&Owner_IDs),
		"owner names contain duplicates"
	);

	assert!(
		!Generator_IDs.is_empty() && !Has_Duplicates(&Generator_IDs),
		"generator ids contain duplicates"
	);

	assert!(
		!Derivation_IDs.is_empty() && !Has_Duplicates(&Derivation_IDs),
		"derivation ids contain duplicates"
	);

	assert!(
		!Artifact_IDs.is_empty() && !Has_Duplicates(&Artifact_IDs),
		"artifact ids contain duplicates"
	);

	assert!(
		!Row_IDs.is_empty() && !Has_Duplicates(&Row_IDs),
		"verification matrix row ids contain duplicates"
	);

	const Required_Declarations: &[(&str, &str)] = &[
		("owner Maintain", "Element/Maintain"),
		("owner Exchange", "Element/Exchange"),
		("owner Common", "Element/Common"),
		(
			"gate PerformanceBudgetCheck",
			"Element/Maintain/PerformanceDocumentation/Source",
		),
		(
			"gate PerformanceBudgetCheck",
			"Element/Maintain/PerformanceCore/Source",
		),
		("matrix gate TemplateCheck", "Element/Maintain/TemplateCore/Source"),
		("artifact Maintain.Template", "Element/Maintain/TemplateCore/Source"),
		(
			"matrix row ownership.artifact-producer",
			"Element/Maintain/Configuration/Source/Ownership/Contract.rs#Finding_Artifact_Without_Producer",
		),
		(
			"matrix row ownership.artifact-producer",
			"Element/Maintain/Configuration/Source/Ownership/Tests.rs",
		),
		(
			"matrix row ownership.artifact-producer",
			".config/land/generated/ownership/Ownership.toml",
		),
	];

	for &(Owner, Path) in Required_Declarations {
		assert!(
			Declared.iter().any(|(Each_Owner, Each_Path)| {
				Each_Owner.as_str() == Owner && Each_Path.as_str() == Path
			}),
			"required metadata declaration missing: {Owner}: {Path}"
		);
	}

	let mut Missing: Vec<String> = Vec::new();

	let mut Missing_Anchors: Vec<String> = Vec::new();

	let mut Invalid_Shapes: Vec<String> = Vec::new();

	let mut Retired_Hits: Vec<String> = Vec::new();

	for (Owner, Path) in &Declared {
		if !Path.is_empty()
			&& (Path.starts_with('/')
				|| Path.contains('\\')
				|| Path.starts_with("./")
				|| Path.starts_with("../")
				|| Path.contains("//"))
		{
			Invalid_Shapes.push(format!("{Owner}: {Path}"));
		}

		if Is_Retired(Path) {
			Retired_Hits.push(format!("{Owner}: {Path}"));
		}

		if Path.is_empty()
			|| Path.contains('*')
			|| Path.contains('<')
			|| Path.contains(' ')
			|| Path.starts_with("Target/")
			|| Path.contains("/Target/")
		{
			continue;
		}

		let Check_Path = Path.split('#').next().unwrap_or(Path.as_str());

		if !Root.join(Check_Path).exists() {
			Missing.push(format!("{Owner}: {Path}"));
		}

		if let Some((Base, Anchor)) = Path.split_once('#') {
			if Root.join(Base).is_file() {
				let Text = std::fs::read_to_string(Root.join(Base))
					.unwrap_or_default();

				if !Text.contains(Anchor) {
					Missing_Anchors.push(format!("{Owner}: {Path}"));
				}
			}
		}
	}

	assert!(
		Retired_Hits.is_empty(),
		"retired split paths remain in registry metadata: {Retired_Hits:?}"
	);

	assert!(
		Missing.is_empty(),
		"registry metadata paths do not exist: {Missing:?}"
	);

	assert!(
		Missing_Anchors.is_empty(),
		"registry metadata anchors are not found in their target files: {Missing_Anchors:?}"
	);

	assert!(
		Missing_Test_Names.is_empty(),
		"verification matrix test names are not found in their target files: {Missing_Test_Names:?}"
	);

	assert!(
		Invalid_Shapes.is_empty(),
		"metadata paths must be root-relative forward-slash paths: {Invalid_Shapes:?}"
	);
}

use crate::Support::Core::Root::Fn as Root;
