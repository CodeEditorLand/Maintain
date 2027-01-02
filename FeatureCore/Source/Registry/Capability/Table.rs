//! # FeatureCore::Registry::Capability::Table: every declared capability row, once
//!
//! ## Contract
//!
//! - `Const`: every declared tier capability, once. Capability names are the tier
//!   names without the `Tier` prefix; defaults and allowed values are canonical here.
//!
//! ## Limits
//!
//! - Plain data table; the barrel `Registry::Capability` declares this module.

/// Every declared tier capability, once. Capability names are the tier names
/// without the `Tier` prefix; defaults and allowed values are canonical here.
pub const Const: &[CapabilityRow] = &[
	CapabilityRow::New(
		"RemoteProcedureCall",

		"Transport",

		"gRPC",

		&["gRPC", "SharedMemory", "Disabled"],

		"Remote procedure call transport tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Impl(
		"Upstream VS Code RPC TypeScript shim over the Vine gRPC host boundary",

		"ReactorRPC/ReactorDomainCommands on the host boundary; upstream shim unchanged",
	),

	CapabilityRow::New(
		"HTTPProxy",

		"Transport",

		"HandRolled",

		&["HandRolled", "Hyper"],

		"HTTP proxy transport tier",
	),

	CapabilityRow::New(
		"Logger",

		"Diagnostics",

		"Standard",

		&["Standard", "Ring"],

		"Logger ring-buffer tier",
	),

	CapabilityRow::New(
		"FileSystem",

		"Host",

		"Layer2",

		&["Layer2", "Layer3", "Layer4", "Node"],

		"Filesystem provider layer",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::Routed)
	.Impl(
		Host_Non_Reactor,

		"ReactorWorkspaceState/ReactorDocuments host boundary behind the upstream VS Code file-service shim",
	),

	CapabilityRow::New(
		"FindFiles",

		"Workbench",

		"Layer3",

		&["Layer3", "Layer4"],

		"Find-files provider layer",
	),

	CapabilityRow::New(
		"Glob",

		"Workbench",

		"JavaScript",

		&["JavaScript", "Native"],

		"Glob engine (upstream TypeScript default, Rust native opt-in)",
	)
	.Impl(
		"Upstream VS Code glob TypeScript",

		"Upstream VS Code glob TypeScript; Native tier selects the Rust glob behind the shim",
	),

	CapabilityRow::New(
		"FileWatcher",

		"Host",

		"Layer4",

		&["Stub", "Layer4"],

		"File watcher tier",
	),

	CapabilityRow::New(
		"SchemeAssets",

		"SchemeAssets",

		"Embedded",

		&["Embedded", "FileSystem", "Hybrid"],

		"Scheme assets embedded tier",
	),

	CapabilityRow::New(
		"Configuration",

		"Workbench",

		"Cache",

		&["Cache", "Eager"],

		"Configuration service tier",
	)
	.Impl(
		"Upstream VS Code configuration service TypeScript",

		"ReactorConfiguration slice at the host boundary; upstream shim unchanged",
	),

	CapabilityRow::New(
		"Diagnostics",

		"Workbench",

		"Full",

		&["Full", "Delta"],

		"Diagnostics collection tier",
	)
	.Impl(
		"Upstream VS Code diagnostics TypeScript",

		"ReactorDiagnostics slice; upstream shim unchanged",
	),

	CapabilityRow::New(
		"Clipboard",

		"Host",

		"Layer3",

		&["Layer3", "Layer4", "Layer5"],

		"Clipboard host boundary",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Impl(Host_Non_Reactor, Host_Reactor),

	CapabilityRow::New(
		"OpenExternal",

		"Host",

		"Layer3",

		&["Layer3", "Layer4"],

		"Open-external host boundary",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Impl(Host_Non_Reactor, Host_Reactor),

	CapabilityRow::New(
		"DocumentMirror",

		"Workbench",

		"Full",

		&["Full", "Lazy"],

		"Document mirror tier",
	)
	.Impl(
		"Upstream VS Code document mirror TypeScript",

		"ReactorDocuments slice; upstream shim unchanged",
	),

	CapabilityRow::New(
		"ExtensionActivation",

		"ExtensionHost",

		"Parallel8",

		&["Sequential", "Parallel4", "Parallel8", "Parallel16"],

		"Extension activation concurrency",
	),

	CapabilityRow::New(
		"ExtensionScan",

		"ExtensionHost",

		"Sequential",

		&["Sequential", "Parallel"],

		"Extension scan concurrency",
	),

	CapabilityRow::New(
		"ModuleCache",

		"ExtensionHost",

		"Simple",

		&["Off", "Simple", "Shared"],

		"Extension-host module cache tier",
	),

	CapabilityRow::New(
		"Telemetry",

		"Diagnostics",

		"Synchronous",

		&["Synchronous", "Batched", "Off"],

		"Telemetry emission tier",
	),

	CapabilityRow::New(
		"IPC",

		"Transport",

		"Mountain",

		&["Mountain", "NodeDeferred", "Node"],

		"IPC transport tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Impl(
		"Upstream VS Code IPC TypeScript shim over the Mountain Rust host boundary (Tauri/Wind channel IPC); legacy ElectronIPC profiles are Electron-shaped shims over Tauri events, not Electron IPC",

		"Shared bounded Reactor::Ring outbound IPC queue compiled in every build; upstream TypeScript shim unchanged",
	),

	CapabilityRow::New(
		"Terminal",

		"Host",

		"Mountain",

		&["Mountain", "Node"],

		"Terminal PTY host tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::Routed)
	.Impl(
		"Upstream VS Code terminal TypeScript shim over the Mountain PTY host boundary",

		"ReactorTerminal/ReactorTerminalState/ReactorTerminalFanout slices; upstream shim unchanged",
	),

	CapabilityRow::New(
		"SCM",

		"Host",

		"Mountain",

		&["Mountain", "Node"],

		"Source control host tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::Routed)
	.Impl(
		"Upstream VS Code SCM TypeScript shim over the Mountain git process host boundary",

		"Upstream shim unchanged; Mountain keeps only native git process commands",
	),

	CapabilityRow::New(
		"Debug",

		"Host",

		"Mountain",

		&["Mountain", "Node"],

		"Debug adapter host tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::Routed)
	.Impl(
		"Native renderer path: stock MainThreadDebugService owns ext-host debug sessions/breakpoints/focus/DAP; LibraryMountain owns the Mountain DAP host boundary (DebugProvider/Debug::Trait/Track Debug effects) as the non-native fallback gated by Common::Surface::Runtime::OwnerGate (NativeExtensionHostRPC::IsActive)",

		"Mountain-native debug sessions and the parallel breakpoint/session store are refused via canonical Surface OwnerGate under native RPC; non-native shells keep the full fallback; ReactorDebug slice",
	),

	CapabilityRow::New(
		"LanguageFeatures",

		"Workbench",

		"Mountain",

		&["Mountain", "Node"],

		"Language-features provider tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::Routed)
	.Impl(
		"Upstream VS Code language-feature TypeScript shim over the Mountain LanguageFeatureProvider host boundary",

		"ReactorProviders slices; upstream shim unchanged",
	),

	CapabilityRow::New(
		"Search",

		"Workbench",

		"Mountain",

		&["Mountain", "Node"],

		"Search provider tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::Routed)
	.Impl(
		"Upstream VS Code search service TypeScript shim over the Mountain search host boundary (SearchProvider + search:* IPC); Mountain owns file-scheme file/text search through the workbench provider OwnerGate; stock ext-host search providers remain only for extension non-file schemes and AI text search",

		"ReactorSearch slice; upstream shim unchanged",
	),

	CapabilityRow::New(
		"OutputChannel",

		"Workbench",

		"Mountain",

		&["Mountain", "Node"],

		"Output channel tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::Routed)
	.Impl(
		"Upstream VS Code output channel TypeScript shim over the Mountain OutputRouter host boundary",

		"ReactorOutput slice; upstream shim unchanged",
	),

	CapabilityRow::New(
		"NativeHost",

		"Host",

		"Mountain",

		&["Mountain", "Node"],

		"Native host command tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::PinnedNative)
	.Impl(Host_Non_Reactor, Host_Reactor),

	CapabilityRow::New(
		"TreeView",

		"Workbench",

		"Mountain",

		&["Mountain", "Node"],

		"Tree view provider tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::Routed)
	.Impl(
		"Upstream VS Code tree view TypeScript shim over the Mountain tree-view bridge host boundary",

		"ReactorSurfaceState/ReactorUIState slices; upstream shim unchanged",
	),

	CapabilityRow::New(
		"Storage",

		"Host",

		"Mountain",

		&["Mountain", "Node"],

		"Storage host tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::Routed)
	.Impl(
		"Upstream VS Code storage TypeScript shim over the Mountain state host boundary",

		"ReactorWorkspaceState slice; upstream shim unchanged",
	),

	CapabilityRow::New(
		"Model",

		"Workbench",

		"Mountain",

		&["Mountain", "Node"],

		"Editor model tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::Routed)
	.Impl(
		"Upstream VS Code editor model TypeScript shim over the Mountain ModelRouter host boundary",

		"ReactorDocuments/ReactorMementos slices; upstream shim unchanged",
	),

	CapabilityRow::New(
		"Tasks",

		"Host",

		"Node",

		&["Mountain", "Node", "WebSocket"],

		"Task execution host tier",
	)
	.Tier_Gate(TierGate::External)
	.Impl(
		"Upstream VS Code tasks TypeScript shim in the stock Node/Cocoon extension host (TierTasks=Node default; Mountain Task path removed)",

		"ReactorTasks slice; upstream shim unchanged",
	),

	CapabilityRow::New(
		"Auth",

		"Host",

		"Mountain",

		&["Mountain", "Node", "WebSocket"],

		"Authentication host tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Impl(
		"Upstream VS Code authentication TypeScript shim over the Mountain authentication provider",

		"AuthenticationProvider over the main-thread provider/session registries and the ExtHostAuthentication reverse routes; upstream shim unchanged",
	),

	CapabilityRow::New(
		"Encryption",

		"Host",

		"Mountain",

		&["Mountain", "Node"],

		"Encryption host tier",
	)
	.Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::Routed)
	.Impl(
		"Upstream VS Code encryption TypeScript shim over the OS/Mountain keychain host boundary",

		Host_Reactor,
	),

	CapabilityRow::New(
		"WebSocket",

		"Transport",

		"Disabled",

		&["Disabled", "Mountain", "Mist"],

		"Land Mist WebSocket transport tier (distinct from the stock upstream ServerWS transport)",
	)
	.Strategy(Strategy::UpstreamTypeScriptShim)
	.Impl(
		"Land Mist WebSocket transport at the Rust host boundary; disabled by default, stock routes use the separate ServerWS capability",

		"Same Land Mist WebSocket transport under ReactorBackend; Stock routes use ServerWS",
	),

	CapabilityRow::New(
		"ExtensionHost",

		"ExtensionHost",

		"Process",

		&["Process", "ServerNode", "WebWorker", "GroveWASM", "Disabled"],

		"Extension host runtime tier: Land Cocoon Process relay, stock ServerNode/WebWorker hosts, GroveWASM, or disabled",
	)
	.Strategy(Strategy::UpstreamTypeScriptShim)
	.Impl(
		"Land Cocoon Process relay over the generated bridge or the stock upstream ServerNode/WebWorker extension host selected by the route",

		"Same extension host runtime under ReactorBackend; the route-conditioned capability value selects the host",
	),

	CapabilityRow::New(
		"ServerNode",

		"ExtensionHost",

		"ServerNode",

		&["ServerNode", "Disabled"],

		"Stock upstream ServerNode extension host runtime tier (distinct from the Land Cocoon Process relay)",
	)
	.Strategy(Strategy::UpstreamTypeScriptShim)
	.Impl(
		"Stock upstream extension host process (vscode-server extensionHostProcess) on the server-served routes",

		"Same stock upstream ServerNode extension host under ReactorBackend",
	),

	CapabilityRow::New(
		"ServerWS",

		"Transport",

		"ServerWS",

		&["ServerWS", "Disabled"],

		"Stock upstream server WebSocket transport tier (distinct from the Land Mist WebSocket tier)",
	)
	.Strategy(Strategy::UpstreamTypeScriptShim)
	.Impl(
		"Stock upstream VS Code ServerWS channel client on the server-served routes; the Land Mist WebSocket transport is a separate typed tier",

		"Same stock upstream server WebSocket transport under ReactorBackend",
	),
];

use crate::Model::{
	CapabilityRow,
	Host_Non_Reactor,
	Host_Reactor,
	Strategy,
	TierGate,
};
