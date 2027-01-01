//! # Boundary::Report: scan Maintain and return its boundary summary
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Result<Summary::ReportSummaryRow, String>`: scans Maintain's
//!   `Configuration/Source` (skipping Maintain's own `Boundary` rule files and
//!   `Boundary.rs`), every Maintain leaf crate's source (`Boundary/Source`,
//!   `Codegen*/Source`, `Compile/Source`, `TelemetryStack/Source`,
//!   `DecisionPolicy/Source`, `Dependency/Source`, `Derive*/Source`,
//!   `FeatureCore/Source`, `Facts/Source`, `Fixture/Source`, `Format/Source`,
//!   `Generator/Source`, `GeneratorRegistry/Source`, `Grammar/Source`,
//!   `Icon/Source`, `Implementation/Source`, `Intake/Configuration/Source`,
//!   `Knowledge/Source`, `KnowledgeCore/Source`, `Manifest/Source`,
//!   `Manual/Source`, `PerformanceCore/Source`,
//!   `PerformanceDocumentation/Source`, `TemplateCore/Source`,
//!   `ToolsCore/Source`, `ConfigurationCore/Source`, `Census/Source`,
//!   `CLIEliminate/Source`, `MaintainDeclaration/Source`,
//!   `DocumentationCore/Source`, `RunFallback/Source`, `RunVariable/Source`,
//!   `RunArgument/Source`, `RunSwitch/Source`, `BuildVariable/Source`,
//!   `BuildFallback/Source`, `BuildTarget/Source`, `BuildEnvironment/Source`,
//!   `BuildManifest/Source`, `BuildError/Source`, `BuildArgument/Source`,
//!   `RunError/Source`, `RunRender/Source`, `RunWorkbench/Source`,
//!   `RunMerge/Source`, `RunProfileModel/Source`, `RunResolve/Source`,
//!   `RunLog/Source`, `RunWatcher/Source`, `RunConfig/Source`,
//!   `RunProfile/Source`, `LanguageAssociations/Source`, `AssetTables/Source`,
//!   `ContributionGraph/Source`, `VerificationMatrix/Source`,
//!   `FeatureMatrix/Source`, `WorkspaceTopology/Source`, `Mine/Source`,
//!   `Oracle/Source`, `Plan/Source`, `Query/Source`, `Receipt/Source`,
//!   `Reconcile/Source`, `Release/Source`, `Repository/Source`,
//!   `Resolve/Source`, `Runtime/Source`, `Scenario/Source`, `Serve/Source`,
//!   `ServiceGraph/Source`, `StateAuthority/Source`, `Transfer/Source`,
//!   `ValidateModel/Source`, `Verify/Source`, `Viewer/Source`, `Watch/Source`)
//!   plus `Configuration/Override` and `Configuration/Generated` when present,
//!   and `Cargo.toml`; checks forbidden references, files, dependencies and
//!   cross-plane `pub use` facades through the shared
//!   `Common::Boundary::Rule::{FacadeRoot, FacadeAllowed}` rule and exception
//!   owner; local barrel re-exports are allowed.
//! - `Summary::ReportSummaryRow`: `Passed` is true when no forbidden references, files,
//!   dependencies or cross-plane facades.
//! - `Crate_Root::Fn(LandRoot)`: resolves the Maintain crate root from either
//!   LandRoot or MaintainRoot.
//! - `Relative_Text::Fn(Root, Path)`: relative path with forward slashes.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - Skips `Target`, `node_modules` and `.git` while walking.
//!
//! Schema index: this file declares its children and owns `Fn`.

pub mod Crate_Root;

pub mod Relative_Text;

pub mod Summary;

/// Scan Maintain and return its boundary summary.
///
/// # Errors
///
/// Returns an error when `Cargo.toml` cannot be read or parsed.
pub fn Fn(LandRoot: &Path) -> Result<Summary::ReportSummaryRow, String> {

	let Root = Crate_Root::Fn(LandRoot);

	let ManifestPath = Root.join("Cargo.toml");

	let Manifest = M!((Hosted::Scan::File::Text(&ManifestPath)) |> Context(ManifestPath.display()))?;

	let mut Summary = Summary::ReportSummaryRow {
		Forbidden_Deps: Deps_Of::Fn(&Manifest),
		..Summary::ReportSummaryRow::default()
	};

	Named_Files::Fn(
		&Root.join("Configuration"),

		&[
			"Keys.json",

			"Classification.json",

			"RouteState.json",

			"Coverage.json",

			"Parity.json",

			"Replay.json",

			"Unobservable.json",
		],

		&mut Summary.Research_Files,
	);

	let Sources = [
		Root.join("Configuration/Source"),

		Root.join("Boundary/Source"),

		Root.join("Dependency/Source"),

		Root.join("TelemetryStack/Source"),

		Root.join("DecisionPolicy/Source"),

		Root.join("Facts/Source"),

		Root.join("Fixture/Source"),

		Root.join("Manifest/Source"),

		Root.join("Manual/Source"),

		Root.join("Mine/Source"),

		Root.join("Plan/Source"),

		Root.join("Receipt/Source"),

		Root.join("Reconcile/Source"),

		Root.join("Resolve/Source"),

		Root.join("Serve/Source"),

		Root.join("ServiceGraph/Source"),

		Root.join("StateAuthority/Source"),

		Root.join("Transfer/Source"),

		Root.join("ValidateModel/Source"),

		Root.join("Verify/Source"),

		Root.join("Viewer/Source"),

		Root.join("Watch/Source"),

		Root.join("CodegenEngine/Source"),

		Root.join("CodegenOutput/Source"),

		Root.join("CodegenProduct/Source"),

		Root.join("CodegenSync/Source"),

		Root.join("CodegenContract/Source"),

		Root.join("CodegenDTO/Source"),

		Root.join("CodegenDTOModel/Source"),

		Root.join("CodegenTier/Source"),

		Root.join("CodegenTransport/Source"),

		Root.join("CodegenDiagnosticRegistry/Source"),

		Root.join("CodegenDirectoryFence/Source"),

		Root.join("CodegenEndpoint/Source"),

		Root.join("CodegenEnvironmentDescriptor/Source"),

		Root.join("CodegenEnvironmentRegistry/Source"),

		Root.join("CodegenFramework/Source"),

		Root.join("CodegenIdentity/Source"),

		Root.join("CodegenLanguageFeatureSurface/Source"),

		Root.join("CodegenMainThreadProtocol/Source"),

		Root.join("CodegenObjectOwnership/Source"),

		Root.join("CodegenPathLayout/Source"),

		Root.join("CodegenProtocol/Source"),

		Root.join("CodegenReverse/Source"),

		Root.join("CodegenServices/Source"),

		Root.join("CodegenSkyBridgeAdapters/Source"),

		Root.join("CodegenTransport/Source"),

		Root.join("CodegenTerminalRegistry/Source"),

		Root.join("CodegenURISchemeRegistry/Source"),

		Root.join("CodegenValueConverters/Source"),

		Root.join("Compile/Source"),

		Root.join("Derive/Source"),

		Root.join("DeriveEditor/Source"),

		Root.join("DeriveChannel/Source"),

		Root.join("DeriveSkyChannel/Source"),

		Root.join("DeriveHandler/Source"),

		Root.join("DeriveDTO/Source"),

		Root.join("DeriveReverse/Source"),

		Root.join("DeriveTransport/Source"),

		Root.join("DeriveImplementation/Source"),

		Root.join("DeriveRun/Source"),

		Root.join("DeriveFactKeys/Source"),

		Root.join("DeriveDiscard/Source"),

		Root.join("DeriveRuntime/Source"),

		Root.join("DeriveTrack/Source"),

		Root.join("FeatureCore/Source"),

		Root.join("Format/Source"),

		Root.join("Generator/Source"),

		Root.join("GeneratorRegistry/Source"),

		Root.join("Grammar/Source"),

		Root.join("Icon/Source"),

		Root.join("Implementation/Source"),

		Root.join("Intake/Configuration/Source"),

		Root.join("Knowledge/Source"),

		Root.join("KnowledgeCore/Source"),

		Root.join("PerformanceDocumentation/Source"),

		Root.join("TemplateCore/Source"),

		Root.join("ToolsCore/Source"),

		Root.join("ConfigurationCore/Source"),

		Root.join("PerformanceCore/Source"),

		Root.join("Census/Source"),

		Root.join("CLIEliminate/Source"),

		Root.join("MaintainDeclaration/Source"),

		Root.join("DocumentationCore/Source"),

		Root.join("RunFallback/Source"),

		Root.join("RunVariable/Source"),

		Root.join("RunArgument/Source"),

		Root.join("RunSwitch/Source"),

		Root.join("BuildVariable/Source"),

		Root.join("BuildFallback/Source"),

		Root.join("BuildTarget/Source"),

		Root.join("BuildEnvironment/Source"),

		Root.join("BuildManifest/Source"),

		Root.join("BuildError/Source"),

		Root.join("BuildArgument/Source"),

		Root.join("RunError/Source"),

		Root.join("RunRender/Source"),

		Root.join("RunWorkbench/Source"),

		Root.join("RunMerge/Source"),

		Root.join("RunProfileModel/Source"),

		Root.join("RunResolve/Source"),

		Root.join("RunLog/Source"),

		Root.join("RunWatcher/Source"),

		Root.join("RunConfig/Source"),

		Root.join("RunProfile/Source"),

		Root.join("LanguageAssociations/Source"),

		Root.join("AssetTables/Source"),

		Root.join("ContributionGraph/Source"),

		Root.join("VerificationMatrix/Source"),

		Root.join("FeatureMatrix/Source"),

		Root.join("WorkspaceTopology/Source"),

		Root.join("Oracle/Source"),

		Root.join("Query/Source"),

		Root.join("Release/Source"),

		Root.join("Repository/Source"),

		Root.join("Runtime/Source"),

		Root.join("Scenario/Source"),

		Root.join("Configuration/Override"),

		Root.join("Configuration/Generated"),
	];

	for Source in Sources {
		if !Source.is_dir() {
			continue;
		}

		for File in Hosted::Walk::FilesAnySkipping::Fn(
			&Source,

			&["rs"],

			&["Target", "node_modules", ".git"],
		) {
			let Relative = Relative_Text::Fn(&Root, &File);

			if Boundary_Rule_File::Fn(&Relative) {
				continue;
			}

			let Text = M!((Hosted::Scan::File::Text(&File)) |> Context(File.display()))?;

			Summary.Files_Scanned += 1;

			for (Line, Token) in Scan_Text::Fn(&Text) {
				Summary
					.Forbidden_Refs
					.push(format!("{}:{Line}: {Token}", File.display()));
			}

			for (Line, Facade) in Facades_Of::Fn(&Text) {
				let Allowed =
					FacadeRoot::Fn(&Facade).is_some_and(|Facade_Root| {
						FacadeAllowed::Fn(&Relative, &Facade_Root)
					});

				if Allowed {
					continue;
				}

				Summary
					.Facades
					.push(format!("{}:{Line}: {Facade}", File.display()));
			}
		}
	}

	Summary.Forbidden_Refs.sort();

	Summary.Research_Files.sort();

	Summary.Forbidden_Deps.sort();

	Summary.Facades.sort();

	Ok(Summary)
}

use std::path::Path;

use Common::Boundary::Rule::{FacadeAllowed, FacadeRoot};

use super::{
	Manifest::Deps_Of,
	Scan::{Boundary_Rule_File, Facades_Of, Named_Files, Scan_Text},
};
