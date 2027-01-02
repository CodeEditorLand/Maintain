//! # FeatureCore::Registry::Feature::Table: every declared feature row, once
//!
//! ## Contract
//!
//! - `Const`: every feature declared once, with its owner, domain, strategy, policy
//!   and implementation. Strategy defaults to `UpstreamTypeScriptShim`; Rust-native
//!   strategies are used only at host boundaries, performance paths and build/control planes.
//!
//! ## Limits
//!
//! - Plain data table; the barrel `Registry::Feature` declares this module.

/// Every feature declared once, with its owner, domain, strategy, policy and
/// implementation. Strategy defaults to `UpstreamTypeScriptShim`; Rust-native
/// strategies are used only at host boundaries, performance paths and
/// build/control planes.
pub const Const: &[FeatureRow] = &[
	// --- Unified core gate (always composed) --------------------------------
	FeatureRow::New(
		"FeatureCore",

		"Mountain",

		"Route",

		Strategy::UpstreamTypeScriptShim,

		Policy::Default,

		"Unified feature-core umbrella: always selected by the composer and expanded into the five route gates",
	)
	.Requires(&[
		"RouteServer",

		"RouteWindow",

		"RouteEmbedded",

		"RouteIPC",

		"RouteCocoon",
	])
	.Hooks(&[
		"feature-gate-honesty",

		"feature-core-conformance",

		"route-profile-parity",
	]),

	// --- Route gates (composer-selected) ------------------------------------
	FeatureRow::New(
		"RouteServer",

		"Mountain",

		"Route",

		Strategy::RustNativeHostBoundary,

		Policy::Route,

		"Server/RemoteWeb workbench host management branch",
	)
	.Impl(
		"Rust-native server management host branch (legacy non-reactor path)",

		"Same Rust-native server host branch under ReactorBackend",
	)
	.Workbenches(&["Server", "RemoteWeb"])
	.Hooks(&["feature-gate-honesty", "route-profile-parity"]),

	FeatureRow::New(
		"RouteWindow",

		"Mountain",

		"Route",

		Strategy::RustNativeHostBoundary,

		Policy::Route,

		"Tauri window builder branch",
	)
	.Impl(
		"Rust-native Tauri window builder host branch",

		"Same Rust-native window builder branch under ReactorBackend",
	)
	.Hosts(&["Tauri"])
	.Hooks(&["feature-gate-honesty", "route-profile-parity"]),

	FeatureRow::New(
		"RouteEmbedded",

		"Mountain",

		"Route",

		Strategy::RustNativeHostBoundary,

		Policy::Route,

		"Tauri asset-protocol embedded workbench branch",
	)
	.Impl(
		"Rust-native embedded asset-protocol host branch",

		"Same Rust-native embedded branch under ReactorBackend",
	)
	.Workbenches(&["Embedded"])
	.Hooks(&["feature-gate-honesty", "route-profile-parity"]),

	FeatureRow::New(
		"RouteIPC",

		"Mountain",

		"Route",

		Strategy::RustNativeHostBoundary,

		Policy::Route,

		"Vanilla IPC channel server over MountainChannelFrame",
	)
	.Impl(
		"Rust-native IPC channel server host branch",

		"Same Rust-native IPC server branch under ReactorBackend",
	)
	.Transports(&[Common::Domain::Route::Dimension::Transport::Enum::TauriChannel.As_Str(), Common::Domain::Route::Dimension::Transport::Enum::TauriIPC.As_Str()])
	.Hooks(&["feature-gate-honesty", "route-profile-parity"]),

	FeatureRow::New(
		"RouteCocoon",

		"Mountain",

		"Route",

		Strategy::RustNativeHostBoundary,

		Policy::Route,

		"Vine gRPC server for the Cocoon extension host",
	)
	.Impl(
		"Rust-native Vine gRPC server host branch",

		"Same Rust-native Vine gRPC server branch under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "route-profile-parity"]),

	FeatureRow::New(
		"DevLog",

		"Mountain",

		"Diagnostics",

		Strategy::UpstreamTypeScriptShim,

		Policy::DevLog,

		"Debug logging via the dev_log! host sink",
	)
	.Impl(
		"dev_log! stderr/session-file sink (non-reactor)",

		"Same dev_log! sink under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "dev-log-sink"]),

	// --- Default members ----------------------------------------------------
	FeatureRow::New(
		"ExtensionHostCocoon",

		"Mountain",

		"ExtensionHost",

		Strategy::Cocoon,

		Policy::Default,

		"Cocoon extension-host runtime (default member)",
	)
	.Impl(
		"Cocoon extension-host runtime behind the upstream VS Code extension-host TypeScript shim",

		"Same Cocoon host; ReactorExtensionState/ReactorExtensionLock slices when enabled",
	)
	.Hooks(&["feature-gate-honesty", "extension-host-conformance"]),

	FeatureRow::New(
		"AirIntegration",

		"Mountain",

		"Host",

		Strategy::UpstreamTypeScriptShim,

		Policy::Default,

		"Air background indexing integration (default member)",
	)
	.Impl(
		"Upstream VS Code file-search shim backed by Air",

		"Same upstream shim; Air ReactorIndexer slice under ReactorIndexing for desktop -reactor profiles",
	)
	.Hooks(&["feature-gate-honesty", "air-indexing"]),

	FeatureRow::New(
		"terminals",

		"Mountain",

		"Host",

		Strategy::UpstreamTypeScriptShim,

		Policy::Default,

		"Integrated terminal support (default member)",
	)
	.Impl(
		"Upstream VS Code terminal TypeScript over the Mountain PTY host boundary",

		"ReactorTerminal/ReactorTerminalState/ReactorTerminalFanout when enabled",
	)
	.Hooks(&["feature-gate-honesty", "terminal-conformance"]),

	FeatureRow::New(
		"Surface_Generated",

		"Mountain",

		"Workbench",

		Strategy::UpstreamTypeScriptShim,

		Policy::Default,

		"Surface generated tree (default member)",
	)
	.Hooks(&["feature-gate-honesty", "surface-tile-contract"]),

	FeatureRow::New(
		"Surface_Override",

		"Mountain",

		"Workbench",

		Strategy::UpstreamTypeScriptShim,

		Policy::Default,

		"Surface authored override tree (default member)",
	)
	.Requires(&["Surface_Generated"])
	.Hooks(&["feature-gate-honesty", "surface-tile-contract"]),

	// --- Opt-in non-reactor features ----------------------------------------
	FeatureRow::New(
		"Debug",

		"Mountain",

		"Diagnostics",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Debug build diagnostics",
	)
	.Hooks(&["feature-gate-honesty"]),

	FeatureRow::New(
		"DebugREPL",

		"Mountain",

		"Diagnostics",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"DebugREPL control plane for live app testing",
	)
	.Requires(&["ResearchPreview"])
	.Impl(
		"Rust-native DebugREPL control plane on the host boundary",

		"Same control plane under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "repl-smoke"]),

	FeatureRow::New(
		"ResearchPreview",

		"Mountain",

		"Diagnostics",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Research-preview instrumentation gate",
	)
	.Hooks(&["feature-gate-honesty"]),

	FeatureRow::New(
		"PluginFS",

		"Mountain",

		"Host",

		Strategy::TauriCommand,

		Policy::OptIn,

		"Opt-in tauri-plugin-fs command registration",
	)
	.Impl(
		"Tauri plugin filesystem commands behind the upstream VS Code file-service shim",

		"Same Tauri commands under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty"]),

	FeatureRow::New(
		"MistDNS",

		"Mountain",

		"Transport",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"Mist Hickory-backed editor.land DNS server",
	)
	.Impl(
		"Rust-native DNS host service (Mist/DNS)",

		"Same DNS service under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "mist-dns"]),

	FeatureRow::New(
		"MistWebSocket",

		"Mountain",

		"Transport",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"Mist WebSocket transport module (TierWebSocket=Mist)",
	)
	.Impl(
		"Rust-native Mist WebSocket transport at the host boundary",

		"Same transport under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "mist-websocket"]),

	FeatureRow::New(
		"TauriProfileACL",

		"Mountain",

		"Host",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"Profile-exact Tauri ACL/CSP projection",
	)
	.Impl(
		"Rust-native per-profile Tauri ACL gate on the host boundary",

		"Same ACL gate under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "tauri-surface-verify"]),

	FeatureRow::New(
		"TauriUpdater",

		"Mountain",

		"Host",

		Strategy::TauriCommand,

		Policy::OptIn,

		"Opt-in tauri-plugin-updater runtime plugin registration",
	)
	.Impl(
		"Tauri updater plugin consuming plugins.updater from the binary.updater owner",

		"Same updater plugin under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "tauri-surface-verify"]),

	FeatureRow::New(
		"trace",

		"Mountain",

		"Diagnostics",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Opt-in trace measurement",
	)
	.Hooks(&["feature-gate-honesty"]),

	FeatureRow::New(
		"Telemetry",

		"Mountain",

		"Diagnostics",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Telemetry tier-gating feature",
	)
	.Hooks(&["feature-gate-honesty"]),

	FeatureRow::New(
		"Test",

		"Mountain",

		"Test",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Test-only tier gate (never selected by product profiles)",
	)
	.Hooks(&["upstream-tests"]),

	// --- Reactor slices (opt-in migration gates) ----------------------------
	FeatureRow::New(
		"ReactorTerminal",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor terminal host slice",
	)
	.Impl(
		"Legacy non-reactor terminal host path (unchanged default)",

		"ReactorTerminal slice at the host boundary",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorConfiguration",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor configuration state slice",
	)
	.Impl(
		"Legacy non-reactor configuration path (unchanged default)",

		"ReactorConfiguration slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorCommands",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor descriptor-backed command dispatch slice",
	)
	.Requires(&["ReactorCapabilities"])
	.Impl(
		"Legacy non-reactor command dispatch path (unchanged default)",

		"ReactorCommands descriptor-backed dispatch slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorRegistry",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor registry slice",
	)
	.Impl(
		"Legacy non-reactor registry path (unchanged default)",

		"ReactorRegistry slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorWorkspaceState",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor workspace state slice",
	)
	.Impl(
		"Legacy non-reactor workspace state path (unchanged default)",

		"ReactorWorkspaceState slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorOutput",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor output channel slice",
	)
	.Impl(
		"Legacy non-reactor output channel path (unchanged default)",

		"ReactorOutput slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorExtensionLock",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor extension lock slice",
	)
	.Impl(
		"Legacy non-reactor extension lock path (unchanged default)",

		"ReactorExtensionLock slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorDocuments",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor documents state slice",
	)
	.Impl(
		"Legacy non-reactor document state path (unchanged default)",

		"ReactorDocuments slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorUIState",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor UI state slice",
	)
	.Impl(
		"Legacy non-reactor UI state path (unchanged default)",

		"ReactorUIState slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorDiagnostics",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor diagnostics slice",
	)
	.Impl(
		"Legacy non-reactor diagnostics path (unchanged default)",

		"ReactorDiagnostics slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorKeybindings",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor keybindings state slice",
	)
	.Impl(
		"Legacy non-reactor keybindings path (unchanged default)",

		"ReactorKeybindings slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorDecorations",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor decorations state slice",
	)
	.Impl(
		"Legacy non-reactor decorations path (unchanged default)",

		"ReactorDecorations slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorRuntime",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor runtime slice",
	)
	.Impl(
		"Legacy non-reactor runtime path (unchanged default)",

		"ReactorRuntime slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorSessions",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor sessions slice",
	)
	.Impl(
		"Legacy non-reactor sessions path (unchanged default)",

		"ReactorSessions slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorLanes",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor bounded lanes slice",
	)
	.Impl(
		"Legacy non-reactor execution path (unchanged default)",

		"ReactorLanes bounded admission slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorSearch",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor search slice",
	)
	.Impl(
		"Legacy non-reactor search path (unchanged default)",

		"ReactorSearch slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorTerminalFanout",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor terminal fanout slice",
	)
	.Impl(
		"Legacy non-reactor terminal fanout path (unchanged default)",

		"ReactorTerminalFanout slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorTauriFanout",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor Tauri event fanout slice",
	)
	.Impl(
		"Legacy non-reactor Tauri fanout path (unchanged default)",

		"ReactorTauriFanout slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorTasks",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor tasks state slice",
	)
	.Impl(
		"Legacy non-reactor tasks path (unchanged default)",

		"ReactorTasks slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorNavigation",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor navigation state slice",
	)
	.Impl(
		"Legacy non-reactor navigation path (unchanged default)",

		"ReactorNavigation slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorDebug",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor debug state slice",
	)
	.Impl(
		"Legacy non-reactor debug path (unchanged default)",

		"ReactorDebug slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorTerminalState",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor terminal state slice",
	)
	.Impl(
		"Legacy non-reactor terminal state path (unchanged default)",

		"ReactorTerminalState slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorWindSync",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor Wind sync slice",
	)
	.Impl(
		"Legacy non-reactor Wind sync path (unchanged default)",

		"ReactorWindSync slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorCapabilities",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor capability routing slice",
	)
	.Impl(
		"Legacy non-reactor capability routing path (unchanged default)",

		"ReactorCapabilities slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorCoverage",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor coverage ledger slice",
	)
	.Impl(
		"Legacy non-reactor coverage path (unchanged default)",

		"ReactorCoverage slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorBestEffort",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor best-effort notify slice",
	)
	.Impl(
		"Legacy non-reactor notify path (unchanged default)",

		"ReactorBestEffort slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorParity",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor parity verification slice",
	)
	.Impl(
		"Legacy non-reactor parity path (unchanged default)",

		"ReactorParity slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorSchema",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor schema slice",
	)
	.Impl(
		"Legacy non-reactor schema path (unchanged default)",

		"ReactorSchema slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorConformance",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor conformance suite gate",
	)
	.Impl(
		"Legacy non-reactor conformance path (unchanged default)",

		"ReactorConformance suite",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorRPC",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor RPC slice",
	)
	.Impl(
		"Legacy non-reactor RPC path (unchanged default)",

		"ReactorRPC slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorProviders",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor providers slice",
	)
	.Impl(
		"Legacy non-reactor providers path (unchanged default)",

		"ReactorProviders slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorLifecycle",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor lifecycle slice",
	)
	.Impl(
		"Legacy non-reactor lifecycle path (unchanged default)",

		"ReactorLifecycle slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorTestProvider",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor test provider slice",
	)
	.Impl(
		"Legacy non-reactor test provider path (unchanged default)",

		"ReactorTestProvider slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorSurfaceState",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor surface state slice",
	)
	.Impl(
		"Legacy non-reactor surface state path (unchanged default)",

		"ReactorSurfaceState slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorCodecs",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor codecs slice",
	)
	.Impl(
		"Legacy non-reactor codecs path (unchanged default)",

		"ReactorCodecs slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorObservation",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor observation slice",
	)
	.Impl(
		"Legacy non-reactor observation path (unchanged default)",

		"ReactorObservation slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorExtensionState",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor extension install state slice",
	)
	.Impl(
		"Legacy non-reactor extension state path (unchanged default)",

		"ReactorExtensionState slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorMainThread",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor main-thread slice",
	)
	.Impl(
		"Legacy non-reactor main-thread path (unchanged default)",

		"ReactorMainThread slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorExtensionMetadata",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor extension metadata slice",
	)
	.Impl(
		"Legacy non-reactor extension metadata path (unchanged default)",

		"ReactorExtensionMetadata slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorMementos",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor mementos slice",
	)
	.Impl(
		"Legacy non-reactor mementos path (unchanged default)",

		"ReactorMementos slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorDomainCommands",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor domain command slice",
	)
	.Impl(
		"Legacy non-reactor domain command path (unchanged default)",

		"ReactorDomainCommands slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorNotificationProgress",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Notification progress coalescing actor (ReactorBackend member)",
	)
	.Impl(
		"Legacy inline notification progress emit (unchanged default)",

		"ReactorNotificationProgress coalescing actor",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorGitProcess",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Git subprocess lifecycle actor (ReactorBackend member)",
	)
	.Impl(
		"Legacy global git PID map (unchanged default)",

		"ReactorGitProcess single-owner git process actor",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorBuild",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::BuildOnly,

		"Build-script-only reactor gate (no runtime dependency)",
	)
	.Impl(
		"Legacy synchronous build pipeline (unchanged default)",

		"Typed incremental build reactor/caches behind ReactorBuild",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	FeatureRow::New(
		"ReactorBackend",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::ReactorUmbrella,

		"ReactorBackend umbrella: every -reactor profile selects it",
	)
	.Requires(Reactor_Umbrella_Members)
	.Impl(
		"Legacy non-reactor implementations (unchanged default)",

		"ReactorBackend umbrella composing every Reactor* slice member",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

	// --- Rest crate ---------------------------------------------------------
	FeatureRow::New(
		"RestReactorBuild",

		"Rest",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Rest single-parse reactor build gate (Browser/Node -reactor profiles)",
	)
	.Hosts(&["Browser", "Node"])
	.Impl(
		"Legacy multi-parse Rest compiler (unchanged default)",

		"Rest single-parse AST reactor build under RestReactorBuild",
	)
	.Hooks(&["feature-gate-honesty", "rest-reactor-build"]),

	FeatureRow::New(
		"TestStage",

		"Rest",

		"Test",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Compile-time upstream test staging gate (Rest)",
	)
	.Hooks(&["upstream-tests", "test-build-contract"]),

	FeatureRow::New(
		"Console",

		"Rest",

		"Diagnostics",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Rest Console telemetry capability",
	)
	.Hooks(&["feature-gate-honesty"]),

	FeatureRow::New(
		"FactScanCacheTest",

		"Rest",

		"Test",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Fact-scan cache test gate",
	)
	.Hooks(&["fact-scan-cache"]),

	// --- Maintain crate -----------------------------------------------------
	FeatureRow::New(
		"Reactor",

		"Maintain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"Maintain stateful sessions (Facts/Derivation/Validate/Build/Asset proactors)",
	)
	.Impl(
		"Legacy synchronous Maintain paths (unchanged default)",

		"Maintain reactor session proactors behind env gates",
	)
	.Hooks(&["feature-gate-honesty", "maintain-reactor-sessions"]),

	FeatureRow::New(
		"TestStage",

		"Maintain",

		"Test",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Compile-time upstream test publishing gate (Maintain)",
	)
	.Hooks(&["upstream-tests", "test-build-contract"]),

	FeatureRow::New(
		"Query",

		"Maintain",

		"Query",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Maintain Query capability",
	)
	.Hooks(&["feature-gate-honesty"]),

	// --- Air crate ----------------------------------------------------------
	FeatureRow::New(
		"ReactorIndexing",

		"Air",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"Air background indexing ReactorIndexer slice (desktop -reactor profiles select ReactorIndexing)",
	)
	.Impl(
		"Legacy inline Air indexing (unchanged when ReactorIndexing is off)",

		"Air ReactorIndexer single-owner indexing reactor under ReactorIndexing",
	)
	.Hooks(&["feature-gate-honesty", "air-indexing-reactor"]),

	FeatureRow::New(
		"MistDNS",

		"Air",

		"Transport",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"Air Mist DNS feature",
	)
	.Impl(
		"Rust-native DNS host service (Air)",

		"Same DNS service under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty"]),

	FeatureRow::New(
		"appimage",

		"Air",

		"Packaging",

		Strategy::OS,

		Policy::OptIn,

		"Linux AppImage packaging feature",
	)
	.Impl(
		"OS packaging integration",

		"Same OS packaging integration under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty"]),

	FeatureRow::New(
		"deb",

		"Air",

		"Packaging",

		Strategy::OS,

		Policy::OptIn,

		"Linux deb packaging feature",
	)
	.Impl(
		"OS packaging integration",

		"Same OS packaging integration under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty"]),

	FeatureRow::New(
		"rpm",

		"Air",

		"Packaging",

		Strategy::OS,

		Policy::OptIn,

		"Linux rpm packaging feature",
	)
	.Impl(
		"OS packaging integration",

		"Same OS packaging integration under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty"]),
];

use crate::Model::{
	FeatureRow,
	Policy,
	Strategy,
};

use crate::Registry::Reactor::Umbrella_Members::Const as Reactor_Umbrella_Members;
