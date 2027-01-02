//! # FeatureCore::Registry::Report::Order: diagnostics presentation order for Mountain features
//!
//! ## Contract
//!
//! - `Const`: presentation order of Mountain features for diagnostics/reporting
//!   (`Manifest::REPORT_ORDER`, `Manifest::Reported()`): the historical DebugREPL
//!   `gates` wire order, then the opt-in host features that order never listed.
//!
//! ## Limits
//!
//! - Registry IDs only; must be a permutation of every Mountain feature
//!   (`report-order-complete` invariant).

/// The presentation order of Mountain features for diagnostics/reporting
/// (`Manifest::REPORT_ORDER`, `Manifest::Reported()`): the historical DebugREPL
/// `gates` wire order (DebugREPL first), then the four opt-in host features
/// that order never listed (`FeatureCore`, `PluginFS`, `TauriProfileACL`,
/// `TauriUpdater`). It references
/// registry IDs only and must be a permutation of every Mountain feature
/// (`report-order-complete` invariant).
pub const Const: &[&str] = &[
	"DebugREPL",
	"ResearchPreview",
	"Debug",
	"DevLog",
	"Telemetry",
	"trace",
	"Test",
	"terminals",
	"ExtensionHostCocoon",
	"AirIntegration",
	"RouteServer",
	"RouteWindow",
	"RouteEmbedded",
	"RouteIPC",
	"RouteCocoon",
	"Surface_Generated",
	"Surface_Override",
	"MistDNS",
	"MistWebSocket",
	"ReactorTerminal",
	"ReactorConfiguration",
	"ReactorCommands",
	"ReactorRegistry",
	"ReactorWorkspaceState",
	"ReactorOutput",
	"ReactorExtensionLock",
	"ReactorDocuments",
	"ReactorUIState",
	"ReactorDiagnostics",
	"ReactorKeybindings",
	"ReactorDecorations",
	"ReactorRuntime",
	"ReactorSessions",
	"ReactorLanes",
	"ReactorSearch",
	"ReactorTerminalFanout",
	"ReactorTauriFanout",
	"ReactorTasks",
	"ReactorNavigation",
	"ReactorDebug",
	"ReactorTerminalState",
	"ReactorWindSync",
	"ReactorCapabilities",
	"ReactorCoverage",
	"ReactorBestEffort",
	"ReactorParity",
	"ReactorSchema",
	"ReactorConformance",
	"ReactorRPC",
	"ReactorProviders",
	"ReactorLifecycle",
	"ReactorTestProvider",
	"ReactorSurfaceState",
	"ReactorCodecs",
	"ReactorObservation",
	"ReactorExtensionState",
	"ReactorMainThread",
	"ReactorExtensionMetadata",
	"ReactorMementos",
	"ReactorDomainCommands",
	"ReactorNotificationProgress",
	"ReactorGitProcess",
	"ReactorBuild",
	"ReactorBackend",
	"FeatureCore",
	"PluginFS",
	"TauriProfileACL",
	"TauriUpdater",
];
