//! # Test::Validate::Validator::Registry::cross_owner_prefixes_exist_cover_verification_leaves_and_reject_retired_split_roots: Cross owner prefixes exist cover verification leaves and reject retired split roots.

/// Cross owner prefixes exist cover verification leaves and reject retired split roots.
#[test]
fn cross_owner_prefixes_exist_cover_verification_leaves_and_reject_retired_split_roots() {

	const Required:&[&str] = &[
		"ValidateModel",

		"Dependency",

		"ServiceGraph",

		"CodegenDTO",

		"CodegenDTOModel",

		"CodegenTier",

		"CodegenTransport",

		"DeriveDTO",

		"DeriveTransport",

		"DeriveSkyChannel",

		"DeriveHandler",

		"FeatureCore",

		"Generator",

		"Boundary",

		"Manifest",

		"Scenario",

		"DecisionPolicy",

		"Grammar",

		"KnowledgeCore",

		"PerformanceDocumentation",

		"TemplateCore",

		"Manual",

		"Facts",

		"ToolsCore",

		"ConfigurationCore",

		"PerformanceCore",

		"Census",

		"CLIEliminate",

		"MaintainDeclaration",

		"DocumentationCore",

		"RunFallback",

		"RunVariable",

		"RunArgument",

		"RunSwitch",

		"RunError",

		"RunRender",

		"RunWorkbench",

		"RunMerge",

		"RunProfile",

		"LanguageAssociations",

		"AssetTables",

		"ContributionGraph",

		"VerificationMatrix",

		"FeatureMatrix",

		"WorkspaceTopology",

		"RunProfileModel",

		"RunResolve",

		"RunConfig",

		"RunLog",

		"RunWatcher",

		"BuildVariable",

		"BuildFallback",

		"BuildTarget",

		"BuildEnvironment",

		"BuildManifest",

		"BuildError",

		"BuildArgument",
	];

	const Required_Prefixes:&[&str] = &[
		"Element/Maintain/Configuration/Source/Registry.rs",

		"Element/Maintain/Configuration/Source/Registry",

		"Element/Maintain/GeneratorRegistry/Source/Library.rs",

		"Element/Maintain/GeneratorRegistry",

		"Element/Maintain/Configuration/Source/Ownership",

		"Element/Maintain/WorkspaceTopology",

		"Element/Maintain/Configuration/Source/Template",

		"Element/Maintain/Configuration/Source/Configuration",

		"Element/Maintain/Configuration/Source/Validate/Registry.rs",

		"Element/Maintain/Cargo.toml",

		"Cargo.toml",

		"Cargo.lock",

		".config/land",
	];

	let Root = Root();

	let Prefixes = LibraryMaintain::Validate::Incremental::Cross_Owner_Prefixes;

	assert!(!Prefixes.is_empty());

	for &Prefix in Prefixes {
		assert!(!Prefix.is_empty(), "cross-owner prefix is empty");

		assert!(
			!Prefix.starts_with('/')
				&& !Prefix.contains('\\')
				&& !Prefix.starts_with("./")
				&& !Prefix.starts_with("../")
				&& !Prefix.contains("//"),

			"cross-owner prefix must be a root-relative forward-slash path: {Prefix}"
		);
	}

	let mut Unique:Vec<&str> = Prefixes.to_vec();

	Unique.sort();

	Unique.dedup();

	assert_eq!(Unique.len(), Prefixes.len(), "cross-owner prefixes contain duplicates");

	let mut Missing:Vec<&str> = Vec::new();

	let mut Uncovered:Vec<&str> = Vec::new();

	let mut Retired_Hits:Vec<&str> = Vec::new();

	for &Prefix in Prefixes {
		if !Root.join(Prefix).exists() {
			Missing.push(Prefix);
		}

		if Prefix.contains("Configuration/Source/Build/Transaction/Mountain")

			|| Prefix.contains("Configuration/Source/Derive")

			|| Prefix.contains("Configuration/Source/Dependency")

			|| Prefix.contains("Configuration/Source/ServiceGraph")

			|| Prefix.contains("Configuration/Source/Template/Stage")

			|| Prefix.contains("Configuration/Source/Template/Render")

			|| Prefix.contains("Configuration/Source/Template/Model")

			|| Prefix.contains("Configuration/Source/Performance/")

			|| Prefix.contains("Configuration/Source/Manual/JSON")

			|| Prefix.contains("Configuration/Source/Manual/Lexeme")

			|| Prefix.contains("Configuration/Source/Manual/Model")

			|| Prefix.contains("Configuration/Source/Manual/Pages")

			|| Prefix.contains("Configuration/Source/Manual/Paths")

			|| Prefix.contains("Configuration/Source/Manual/Render")

			|| Prefix.contains("Configuration/Source/Manual/Text")

			|| Prefix.contains("Configuration/Source/Manual/Write")

			|| Prefix.contains("Configuration/Source/Facts")

			|| Prefix.contains("Configuration/Source/Configuration/")

			|| Prefix.contains("Configuration/Source/Census")

			|| Prefix.contains("Configuration/Source/Adapter")

			|| Prefix.contains("Configuration/Source/Assembly")

			|| Prefix.contains("Configuration/Source/Uses")

			|| Prefix.contains("Configuration/Source/Documentation/")

			|| Prefix.contains("Configuration/Source/Build/Contract/Argument/Variable")

			|| Prefix.contains("Configuration/Source/Build/Contract/Fallback")

			|| Prefix.contains("Configuration/Source/Build/Contract/Target")

			|| Prefix.contains("Configuration/Source/Build/Contract/Environment")

			|| Prefix.contains("Configuration/Source/Build/Contract/Manifest")

			|| Prefix.contains("Configuration/Source/Build/Contract/Error")

			|| Prefix.contains("Configuration/Source/Build/Contract/Argument")

			|| Prefix.contains("Configuration/Source/Run/Entry/Error")

			|| Prefix.contains("Configuration/Source/Run/Values/Environment/Render")

			|| Prefix.contains("Configuration/Source/Run/Values/Environment/Merge/Workbench")

			|| Prefix.contains("Configuration/Source/Run/Values/Environment/Merge/Filter")

			|| Prefix.contains("Configuration/Source/Run/Values/Environment/Merge/Validate")

			|| Prefix.contains("Configuration/Source/Run/Setup/Profile/Model")

			|| Prefix.contains("Configuration/Source/Run/Setup/Profile")

			|| Prefix.contains("Configuration/Source/LanguageAssociations/Model")

			|| Prefix.contains("Configuration/Source/LanguageAssociations/Compute")

			|| Prefix.contains("Configuration/Source/LanguageAssociations/Facts")

			|| Prefix.contains("Configuration/Source/AssetTables/Model")

			|| Prefix.contains("Configuration/Source/AssetTables/Compute")

			|| Prefix.contains("Configuration/Source/AssetTables/Facts")

			|| Prefix.contains("Configuration/Source/ContributionGraph/Model")

			|| Prefix.contains("Configuration/Source/ContributionGraph/Facts")

			|| Prefix.contains("Configuration/Source/VerificationMatrix/Model")

			|| Prefix.contains("Configuration/Source/VerificationMatrix/Render")

			|| Prefix.contains("Configuration/Source/VerificationMatrix/Evaluate")

			|| Prefix.contains("Configuration/Source/VerificationMatrix/Registry")

			|| Prefix.contains("Configuration/Source/FeatureMatrix/Contract")

			|| Prefix.contains("Configuration/Source/FeatureMatrix/Cargo")

			|| Prefix.contains("Configuration/Source/FeatureMatrix/Facts")

			|| Prefix.contains("Configuration/Source/Build/Resolution/WorkspaceTopology")

			|| Prefix.contains("Configuration/Source/Run/Setup/Config")

			|| Prefix.contains("Configuration/Source/Run/Lifecycle/Log")

			|| Prefix.contains("Configuration/Source/Watch")

			|| Prefix.contains("Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher")

			|| Prefix.contains("Configuration/Source/Run/Values/Fallback")

			|| Prefix.contains("Configuration/Source/Run/Setup/Argument")

			|| Prefix.contains("Configuration/Source/Run/Values/Environment/Switch")

			|| Prefix.contains("Configuration/Source/CLI/Eliminate")

			|| Prefix.contains("Element/Maintain/Generator/Source/Registry")

		{
			Retired_Hits.push(Prefix);
		}
	}

	for &Crate in Required {
		if !Prefixes.iter().any(|Prefix| {
			Prefix.starts_with(&format!("Element/Maintain/{Crate}/"))
		}) {
			Uncovered.push(Crate);
		}
	}

	assert!(
		Missing.is_empty(),

		"cross-owner prefixes do not exist: {Missing:?}"
	);

	assert!(
		Retired_Hits.is_empty(),

		"retired split paths remain in cross-owner prefixes: {Retired_Hits:?}"
	);

	assert!(
		Uncovered.is_empty(),

		"verification-relevant leaf crates are not cross-owner prefixes: {Uncovered:?}"
	);

	let mut Missing_Required:Vec<&str> = Vec::new();

	for &Required in Required_Prefixes {
		if !Prefixes.contains(&Required) {
			Missing_Required.push(Required);
		}
	}

	assert!(
		Missing_Required.is_empty(),

		"required cross-owner metadata prefixes are missing: {Missing_Required:?}"
	);

	let Maintain = Root.join("Element/Maintain");

	let mut Uncovered_Leaves:Vec<String> = Vec::new();

	for Entry in std::fs::read_dir(&Maintain).expect("Maintain leaf directory") {
		let Entry = Entry.expect("Maintain leaf entry");

		let Crate_Path = Entry.path();

		if !Crate_Path.join("Cargo.toml").is_file() {
			continue;
		}

		let Source = Crate_Path.join("Source");

		if !Source.is_dir() {
			continue;
		}

		let Name = Entry.file_name().to_string_lossy().to_string();

		let mut Owns_Verification_Module = false;

		for Module in [
			"Report",

			"Options",

			"Cache",

			"Provenance",

			"Registry",

			"Validate",

			"Gate",

			"Incremental",

			"Template",

			"Manifest",

			"Policy",
		] {
			if Source.join(Module).exists() || Source.join(format!("{Module}.rs")).exists() {
				Owns_Verification_Module = true;

				break;
			}
		}

		if !Owns_Verification_Module {
			continue;
		}

		if !Prefixes.iter().any(|Prefix| Prefix.starts_with(&format!("Element/Maintain/{Name}/"))) {
			Uncovered_Leaves.push(Name);
		}
	}

	assert!(
		Uncovered_Leaves.is_empty(),

		"leaf crates owning verification/metadata modules are not cross-owner prefixes: {Uncovered_Leaves:?}"
	);

	let Manifest_Text = std::fs::read_to_string(Root.join("Cargo.toml")).expect("root Cargo.toml");

	let mut Unlisted:Vec<String> = Vec::new();

	for &Prefix in Prefixes {
		if let Some(Rest) = Prefix.strip_prefix("Element/Maintain/") {
			if let Some(Crate_Name) = Rest.strip_suffix("/Source") {
				if !Crate_Name.contains('/') {
					if !Root.join("Element/Maintain").join(Crate_Name).join("Cargo.toml").is_file()

						|| !Manifest_Text.contains(&format!("\"Element/Maintain/{Crate_Name}\""))

					{
						Unlisted.push(Crate_Name.to_string());
					}
				}
			}
		}
	}

	assert!(
		Unlisted.is_empty(),

		"cross-owner leaf crate prefixes lack workspace manifests/membership: {Unlisted:?}"
	);

	let Cross_Owner = LibraryMaintain::Validate::Incremental::Cross_Owner_Changed;

	for Path in [
		"Element/Maintain/Configuration/Source/Registry.rs",

		"Element/Maintain/GeneratorRegistry/Source/Library.rs",

		"Element/Maintain/ValidateModel/Source/Report.rs",

		"Element/Maintain/Dependency/Source/Drift.rs",

		"Element/Maintain/ServiceGraph/Source/Check.rs",

		"Element/Maintain/CodegenDTO/Source/Generator/DTO.rs",

		"Element/Maintain/DeriveDTO/Source/DTO.rs",

		"Element/Maintain/FeatureCore/Source/Registry.rs",

		"Element/Maintain/Generator/Source/Provenance.rs",

		"Element/Maintain/Boundary/Source/Check.rs",

		"Element/Maintain/Manifest/Source/Cargo.rs",

		"Element/Maintain/Scenario/Source/Cache.rs",

		"Element/Maintain/DecisionPolicy/Source/Gate.rs",

		"Element/Maintain/Grammar/Source/Template.rs",

		"Element/Maintain/KnowledgeCore/Source/Ask.rs",

		"Element/Maintain/TemplateCore/Source/Render.rs",

		"Element/Maintain/PerformanceDocumentation/Source/Library.rs",

		"Element/Maintain/Manual/Source/Pages.rs",

		"Element/Maintain/Facts/Source/Ensure.rs",

		"Element/Maintain/ToolsCore/Source/NLS.rs",

		"Element/Maintain/ConfigurationCore/Source/Binary/Sign/Windows.rs",

		"Element/Maintain/PerformanceCore/Source/Catalog.rs",

		"Element/Maintain/Census/Source/Walk.rs",

		"Element/Maintain/CLIEliminate/Source/Process/Run.rs",

		"Element/Maintain/MaintainDeclaration/Source/Assembly.rs",

		"Element/Maintain/DocumentationCore/Source/Policy.rs",

		"Element/Maintain/RunFallback/Source/Switch.rs",

		"Element/Maintain/RunVariable/Source/DirEnvironmentVariable.rs",

		"Element/Maintain/RunArgument/Source/Library.rs",

		"Element/Maintain/RunSwitch/Source/Apply.rs",

		"Element/Maintain/RunError/Source/Library.rs",

		"Element/Maintain/RunRender/Source/Format.rs",

		"Element/Maintain/RunWorkbench/Source/Names.rs",

		"Element/Maintain/RunMerge/Source/Validate.rs",

		"Element/Maintain/RunProfileModel/Source/Entry.rs",

		"Element/Maintain/RunConfig/Source/New.rs",

		"Element/Maintain/RunProfile/Source/Resolve/Load.rs",

		"Element/Maintain/LanguageAssociations/Source/Model.rs",

		"Element/Maintain/AssetTables/Source/Model.rs",

		"Element/Maintain/ContributionGraph/Source/Model.rs",

		"Element/Maintain/VerificationMatrix/Source/Model.rs",

		"Element/Maintain/FeatureMatrix/Source/Contract.rs",

		"Element/Maintain/WorkspaceTopology/Source/Model.rs",

		"Element/Maintain/RunResolve/Source/Library.rs",

		"Element/Maintain/RunLog/Source/Line/Start.rs",

		"Element/Maintain/RunWatcher/Source/Changed.rs",

		"Element/Maintain/BuildVariable/Source/Build/CompilerEnvironmentVariable.rs",

		"Element/Maintain/BuildFallback/Source/Name.rs",

		"Element/Maintain/BuildTarget/Source/Detect.rs",

		"Element/Maintain/BuildEnvironment/Source/Plist.rs",

		"Element/Maintain/BuildManifest/Source/Library.rs",

		"Element/Maintain/BuildError/Source/Library.rs",

		"Element/Maintain/BuildArgument/Source/Library.rs",

		"Element/Maintain/KnowledgeCore",

		"Element/Maintain/ValidateModel",

		"Cargo.toml",

		"Cargo.lock",

		".config/land/profiles.toml",
	] {
		assert!(
			Cross_Owner(&[String::from(Path)]),

			"cross-owner change not detected: {Path}"
		);
	}

	for Path in [
		"Element/Common/Source/A.ts",

		"Element/Maintain/CodegenEngine/Source/Engine/Contract.rs",

		"Element/Maintain/Configuration/Source/Validate/Check/Provenance.rs",

		"README.md",
	] {
		assert!(
			!Cross_Owner(&[String::from(Path)]),

			"unrelated change treated as cross-owner: {Path}"
		);
	}
}

use LibraryMaintain::Validate::Incremental;

use crate::Support::Core::Root::Fn as Root;
