//! # FeatureConformance::Contract: paths, versions and policy vocabulary
//!
//! ## Contract
//!
//! - `MUST` hold the domain version, the domain ID, every repository-relative
//!   path the conformance derivation reads or emits, and the closed policy and
//!   status vocabularies as constants.
//! - `MUST NOT` hold parsing, classification or decision logic; the sibling
//!   modules own it.
//!
//! ## Limits
//!
//! - Paths are repository-relative and forward-slashed; `Join` splits on `/` so
//!   the same spelling works on Windows and POSIX.

use std::path::{Path, PathBuf};

/// Bump when a semantic change alters the emitted conformance matrix,
/// report, certificate or baseline projection.
pub const Version:&str = "feature-conformance/2";

/// Domain ID registered with `Hosted::Derivation::Domain`.
pub const DomainID:&str = "Maintain.FeatureConformance";

/// Producer name carried by generated banners and the certificate.
pub const Generator:&str = "Maintain FeatureConformance";

/// Exact command that regenerates the matrix, report and certificate.
pub const Regen:&str = "cargo run -q -p Maintain -- FeatureConformance";

/// Exact command that explicitly accepts the current matrix as the new
/// behavior-loss baseline.
pub const Accept_Baseline_Regen:&str =
	"cargo run -q -p Maintain -- FeatureConformance --AcceptBaseline";

/// Generated artifact directory, relative to the Land root.
pub const ArtifactDirectory:&str = ".config/land/generated/feature-conformance";

/// Repository-relative path of the generated human-readable report.
pub const ReportPath:&str =
	".config/land/generated/feature-conformance/Report.md";

/// Repository-relative path of the generated canonical certificate.
pub const CertificatePath:&str =
	".config/land/generated/feature-conformance/Certificate.json";

/// Repository-relative path of the generated typed behavior-loss baseline
/// projection. It is compiled into the owner and written only by the explicit
/// `--AcceptBaseline` command, never by `Machine::Emit`.
pub const BaselinePath:&str =
	"Element/Maintain/Configuration/FeatureConformance/Baseline.rs";

/// Mountain's Cargo manifest: every declared product feature must be
/// classified by the FeatureCore registry.
pub const MountainManifest:&str = "Element/Mountain/Cargo.toml";

/// Rest's Cargo manifest: product features owned by Rest must be classified by
/// the FeatureCore registry.
pub const RestManifest:&str = "Element/Rest/Cargo.toml";

/// Cargo features that are deliberately outside the product feature registry:
/// test-only and internal research gates. Each entry is a documented policy
/// exception, never a silent skip.
pub const Non_Product_Cargo_Features:&[(&str, &str)] = &[
	("default", "Cargo default set, not a feature"),

	("TestStage", "test-only build gate; product builds never enable it"),

	("FactScanCacheTest", "test-only fact-scan cache gate"),

	("Query", "Maintain internal query/ratchet gate; not a product feature"),

	("Console", "Rest internal development/research gate"),
];

/// First-party source roots scanned for forked feature registries.
pub const Fork_Scan_Roots:&[&str] = &[
	"Element/Maintain/Configuration/Source",

	"Element/Maintain/Boundary/Source",

	"Element/Maintain/TelemetryStack/Source",

	"Element/Maintain/DecisionPolicy/Source",

	"Element/Maintain/Dependency/Source",

	"Element/Maintain/Facts/Source",

	"Element/Maintain/Fixture/Source",

	"Element/Maintain/Manifest/Source",

	"Element/Maintain/Manual/Source",

	"Element/Maintain/Mine/Source",

	"Element/Maintain/Plan/Source",

	"Element/Maintain/Receipt/Source",

	"Element/Maintain/Reconcile/Source",

	"Element/Maintain/Resolve/Source",

	"Element/Maintain/Serve/Source",

	"Element/Maintain/ServiceGraph/Source",

	"Element/Maintain/StateAuthority/Source",

	"Element/Maintain/Transfer/Source",

	"Element/Maintain/ValidateModel/Source",

	"Element/Maintain/Verify/Source",

	"Element/Maintain/Viewer/Source",

	"Element/Maintain/Watch/Source",

	"Element/Maintain/Derive/Source",

	"Element/Maintain/DeriveEditor/Source",

	"Element/Maintain/DeriveChannel/Source",

	"Element/Maintain/DeriveSkyChannel/Source",

	"Element/Maintain/DeriveHandler/Source",

	"Element/Maintain/DeriveDTO/Source",

	"Element/Maintain/DeriveReverse/Source",

	"Element/Maintain/DeriveTransport/Source",

	"Element/Maintain/DeriveImplementation/Source",

	"Element/Maintain/DeriveRun/Source",

	"Element/Maintain/DeriveFactKeys/Source",

	"Element/Maintain/DeriveDiscard/Source",

	"Element/Maintain/DeriveRuntime/Source",

	"Element/Maintain/DeriveTrack/Source",

	"Element/Maintain/CodegenEngine/Source",

	"Element/Maintain/CodegenOutput/Source",

	"Element/Maintain/CodegenProduct/Source",

	"Element/Maintain/CodegenSync/Source",

	"Element/Maintain/CodegenContract/Source",

	"Element/Maintain/CodegenDTO/Source",

	"Element/Maintain/CodegenDTOModel/Source",

	"Element/Maintain/CodegenTier/Source",

	"Element/Maintain/CodegenTransport/Source",

	"Element/Maintain/CodegenDiagnosticRegistry/Source",

	"Element/Maintain/CodegenDirectoryFence/Source",

	"Element/Maintain/CodegenEndpoint/Source",

	"Element/Maintain/CodegenEnvironmentDescriptor/Source",

	"Element/Maintain/CodegenEnvironmentRegistry/Source",

	"Element/Maintain/CodegenFramework/Source",

	"Element/Maintain/CodegenIdentity/Source",

	"Element/Maintain/CodegenLanguageFeatureSurface/Source",

	"Element/Maintain/CodegenMainThreadProtocol/Source",

	"Element/Maintain/CodegenObjectOwnership/Source",

	"Element/Maintain/CodegenPathLayout/Source",

	"Element/Maintain/CodegenProtocol/Source",

	"Element/Maintain/CodegenReverse/Source",

	"Element/Maintain/CodegenServices/Source",

	"Element/Maintain/CodegenSkyBridgeAdapters/Source",

	"Element/Maintain/CodegenTransport/Source",

	"Element/Maintain/CodegenTerminalRegistry/Source",

	"Element/Maintain/CodegenURISchemeRegistry/Source",

	"Element/Maintain/CodegenValueConverters/Source",

	"Element/Maintain/Format/Source",

	"Element/Maintain/Generator/Source",

	"Element/Maintain/GeneratorRegistry/Source",

	"Element/Maintain/Icon/Source",

	"Element/Maintain/Implementation/Source",

	"Element/Maintain/Knowledge/Source",

	"Element/Maintain/KnowledgeCore/Source",

	"Element/Maintain/PerformanceDocumentation/Source",

	"Element/Maintain/TemplateCore/Source",

	"Element/Maintain/ToolsCore/Source",

	"Element/Maintain/ConfigurationCore/Source",

	"Element/Maintain/PerformanceCore/Source",

	"Element/Maintain/Census/Source",

	"Element/Maintain/CLIEliminate/Source",

	"Element/Maintain/MaintainDeclaration/Source",

	"Element/Maintain/DocumentationCore/Source",

	"Element/Maintain/RunFallback/Source",

	"Element/Maintain/RunVariable/Source",

	"Element/Maintain/RunArgument/Source",

	"Element/Maintain/RunSwitch/Source",

	"Element/Maintain/BuildVariable/Source",

	"Element/Maintain/BuildFallback/Source",

	"Element/Maintain/BuildTarget/Source",

	"Element/Maintain/BuildEnvironment/Source",

	"Element/Maintain/BuildManifest/Source",

	"Element/Maintain/BuildError/Source",

	"Element/Maintain/BuildArgument/Source",

	"Element/Maintain/RunError/Source",

	"Element/Maintain/RunRender/Source",

	"Element/Maintain/RunWorkbench/Source",

	"Element/Maintain/RunMerge/Source",

	"Element/Maintain/RunProfileModel/Source",

	"Element/Maintain/RunResolve/Source",

	"Element/Maintain/RunLog/Source",

	"Element/Maintain/RunWatcher/Source",

	"Element/Maintain/RunConfig/Source",

	"Element/Maintain/RunProfile/Source",

	"Element/Maintain/LanguageAssociations/Source",

	"Element/Maintain/AssetTables/Source",

	"Element/Maintain/ContributionGraph/Source",

	"Element/Maintain/VerificationMatrix/Source",

	"Element/Maintain/FeatureMatrix/Source",

	"Element/Maintain/WorkspaceTopology/Source",

	"Element/Maintain/Compile/Source",

	"Element/Maintain/Grammar/Source",

	"Element/Maintain/Intake/Configuration/Source",

	"Element/Maintain/Oracle/Source",

	"Element/Maintain/Query/Source",

	"Element/Maintain/Release/Source",

	"Element/Maintain/Repository/Source",

	"Element/Maintain/Runtime/Source",

	"Element/Maintain/Scenario/Source",

	"Element/Maintain/FeatureCore/Source",

	"Element/Mountain/Configuration/Source",
];

/// Source directory whose own files are allowed to declare the canonical
/// feature registry.
pub const Canonical_Registry_Directory:&str =
	"Element/Maintain/FeatureCore/Source";

/// The fork scanner's own source directory: it holds the signature literals
/// it looks for, not a feature table, so the lexical scan skips it.
pub const Scanner_Directory:&str =
	"Element/Maintain/Configuration/Source/FeatureConformance";

/// Policy vocabulary for an unavailable cell. Only `NotApplicable`,
/// `ReactorOnly`, `LegacyOnly`, `OptInRequired` and `BuildOnly` are acceptable
/// omissions; `DeclaredUnavailable` and `Unclassified` fail the gate.
pub const Omission_NotApplicable:&str = "NotApplicable";

pub const Omission_ReactorOnly:&str = "ReactorOnly";

pub const Omission_LegacyOnly:&str = "LegacyOnly";

pub const Omission_OptInRequired:&str = "OptInRequired";

pub const Omission_BuildOnly:&str = "BuildOnly";

pub const Omission_DeclaredUnavailable:&str = "DeclaredUnavailable";

pub const Omission_Unclassified:&str = "Unclassified";

/// The acceptable omission policies (no unclassified or declared-unavailable
/// omission may survive validation).
pub const Accepted_Omissions:&[&str] = &[
	Omission_NotApplicable,

	Omission_ReactorOnly,

	Omission_LegacyOnly,

	Omission_OptInRequired,

	Omission_BuildOnly,
];

/// Selection labels: whether a cell is on by default or only when opted in.
pub const Selection_Default:&str = "Default";

pub const Selection_OptIn:&str = "OptIn";

pub const Selection_Mixed:&str = "Mixed";

pub const Selection_Unavailable:&str = "Unavailable";

pub const Selection_Unclassified:&str = "Unclassified";

/// Availability label used when no classification exists.
pub const Availability_Unavailable:&str = "Unavailable";

pub const Availability_Unclassified:&str = "Unclassified";

pub const Availability_Degraded:&str = "Degraded";

/// Parity status vocabulary across the Legacy and Reactor plans.
pub const Parity_Both:&str = "BothAvailable";

pub const Parity_ReactorOnly:&str = "ReactorOnly";

pub const Parity_LegacyOnly:&str = "LegacyOnly";

pub const Parity_OptIn:&str = "OptInOnly";

pub const Parity_NotApplicable:&str = "NotApplicable";

pub const Parity_ReactorDropped:&str = "ReactorDropped";

pub const Parity_LegacyDropped:&str = "LegacyDropped";

pub const Parity_DeclaredUnavailable:&str = "DeclaredUnavailable";

pub const Parity_Unclassified:&str = "Unclassified";

/// Regression status vocabulary against the behavior-loss baseline.
pub const Regression_Dropped:&str = "Dropped";

pub const Regression_Lost:&str = "Lost";

pub const Regression_DefaultLost:&str = "DefaultLost";

pub const Regression_Degraded:&str = "Degraded";

pub const Regression_StrategyChanged:&str = "StrategyChanged";

/// Inputs hashed into the engine fingerprint as files, in a fixed order. Every
/// direct file the conformance derivation reads is listed here; the owning
/// manifests, the profile environments and the FeatureCore registry are
/// expanded through `FingerprintDirectories`.
pub const FingerprintFiles:&[&str] = &[
	".config/land/profiles.toml",

	".config/land/generated/pairings.toml",

	".config/land/generated/Profile_Descriptors.rs",

	"Element/Mountain/Cargo.toml",

	"Element/Rest/Cargo.toml",

	"Element/Maintain/Cargo.toml",

	"Element/Air/Cargo.toml",
];

/// Inputs hashed into the engine fingerprint as directories, in a fixed
/// order. The baseline is handled separately because it may be absent before
/// the first explicit `--AcceptBaseline`.
pub const FingerprintDirectories:&[&str] = &[
	".config/land/generated/profiles",

	"Element/Maintain/Configuration/Source/FeatureCore",

	"Element/Maintain/FeatureCore/Source",

	"Element/Maintain/Configuration/Source/FeatureConformance",
];

/// Join a repository-relative, forward-slashed path onto the Land root.
pub fn Join(Root:&Path, Relative:&str) -> PathBuf {

	let mut Out = Root.to_path_buf();

	for Part in Relative.split('/') {
		if !Part.is_empty() {
			Out.push(Part);
		}
	}

	Out
}

