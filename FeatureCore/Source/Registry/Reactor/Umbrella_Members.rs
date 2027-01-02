//! # FeatureCore::Registry::Reactor::Umbrella_Members: canonical ReactorBackend members
//!
//! ## Contract
//!
//! - `Const`: the canonical `ReactorBackend` umbrella members, in canonical order:
//!   every declared Mountain `Reactor*` feature except the umbrella itself.
//!
//! ## Limits
//!
//! - Pure membership data; the feature table imports it for `ReactorBackend.Requires`.

/// The `ReactorBackend` umbrella members, in canonical order: every
/// declared Mountain `Reactor*` feature except the umbrella itself.
pub const Const: &[&str] = &[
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
];
