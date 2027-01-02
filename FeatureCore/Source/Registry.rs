//! # FeatureCore::Registry: the one canonical feature and capability registry
//!
//! ## Contract
//!
//! - `Features()`: every declared feature of every build/flavor crate
//!   (`Mountain`, `Rest`, `Maintain`, `Air`), each declared once with its
//!   stable ID, owner, domain, strategy (default `UpstreamTypeScriptShim`),
//!   requirements, non-reactor and reactor implementations, availability
//!   constraints, policy, test hooks, provenance and summary.
//! - `Capabilities()`: every tier capability and its allowed values, once.
//! - `Tier_Feature_Rows()` / `Tier_Feature_Of`: the tier/flag to Cargo feature
//!   mapping (`TierWebSocket=Mist` -> `MistWebSocket`, truthy `MistDNS` ->
//!   `MistDNS`), derived only from this registry.
//! - `Reactor_Umbrella_Members` / `Reactor_Not_Umbrella`: the canonical
//!   `ReactorBackend` membership; `Reactor_Not_Umbrella` names the slices that
//!   are declared and gate code but are intentionally not umbrella members yet.
//! - `Reactor_Umbrella_Forward`: build-dependency features the `ReactorBackend`
//!   umbrella forwards as `<Dependency>/<Feature>` entries in the Mountain
//!   `[features]` table; `Profile_Descriptor::Invariants` checks the authored
//!   manifest against it.
//! - `Read_Manifests(Root)`: the owning Cargo `[features]` tables, used only to
//!   prove the authored manifests agree with this registry (the registry is the
//!   canonical owner; manifests stay authored until parity is verified).
//! - Runtime classification: the four `debug-electron*` profiles are
//!   Tauri-built Mountain packages using legacy Electron-compat shims
//!   (`Shell="Electron"`, `Workbench="Desktop"`, `Transport="ElectronIPC"`).
//!   Wind installs Electron globals over Tauri, Rest polyfills
//!   `ipcRenderer`/`process`, and Sky's Electron layout uses Tauri events; no
//!   profile runs Electron. Implementation descriptions below name the
//!   Tauri/Wind host boundary rather than an Electron runtime.
//!
//! ## Limits
//!
//! - Holds declarations and pure lookups only; `Resolve` owns profile
//!   resolution, `Validate` owns invariant decisions and `Render` owns text.
//! - A feature ID is the Cargo feature name for Cargo features. Capability
//!   names are the tier names without the `Tier` prefix; their stable ID is
//!   `Tier.<Name>`.

/// Validates one TierFeatureRow row: Key is required.
pub fn Validate_TierFeatureRow(Body: &TierFeatureRow) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from("FeatureCoreTierFeatureRow: Key is required"));
	}

	Ok(())
}

// Canonical FeatureCoreTierFeatureRow Container kind (`Body = TierFeatureRow`).
Carrier::Define_Container_Kind!(
	TierFeatureRowKind,
	"FeatureCoreTierFeatureRow",
	TierFeatureRow,
	Columns = ["Key", "Value", "Feature"],
	Validate = Validate_TierFeatureRow
);

/// Canonical Container row for one TierFeatureRow.
pub type TierFeatureRowContainer = Carrier::Row<TierFeatureRowKind>;

impl TierFeatureRow {
	/// Wraps this TierFeatureRow row as one canonical Container row.
	pub fn As_Container(&self) -> TierFeatureRowContainer {
		TierFeatureRowContainer::From_Body(
			format!("FeatureCoreTierFeatureRow:{}", self.Key),
			self.clone(),
		)
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use super::Model::{
	CapabilityRow,
	FeatureRow,
	Host_Non_Reactor,
	Host_Reactor,
	Policy,
	Strategy,
	TierGate,
};

/// One row of the tier/flag to Cargo feature mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TierFeatureRow {
	/// Resolved-environment key (`TierWebSocket`).
	pub Key: &'static str,

	/// Resolved-environment value that selects the feature (`Mist`).
	pub Value: &'static str,

	/// Cargo feature selected (`MistWebSocket`).
	pub Feature: &'static str,
}

/// The tier/flag to Cargo feature mapping. Only flags whose implementation is
/// feature-gated are mapped; the truthy `MistDNS` flag is handled by
/// `Tier_Feature_Of` exactly like the previous table.
pub const TIER_FEATURES: &[TierFeatureRow] = &[TierFeatureRow {
	Key: "TierWebSocket",

	Value: "Mist",

	Feature: "MistWebSocket",
}];

/// The `ReactorBackend` umbrella members, in canonical order: every
/// declared Mountain `Reactor*` feature except the umbrella itself.
pub const Reactor_Umbrella_Members: &[&str] = &[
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

/// Declared `Reactor*` slices that gate code but are intentionally not
/// `ReactorBackend` members yet. Empty: every declared Mountain `Reactor*`
/// slice is an umbrella member; the list stays as the registry's explicit
/// classification point for any future slice that must remain opt-in.
pub const Reactor_Not_Umbrella: &[&str] = &[];

/// Build-dependency features the `ReactorBackend` umbrella forwards as
/// `<Dependency>/<Feature>` entries in the Mountain `[features]` table.
/// Profiles select only `ReactorBackend`; each forward compiles the owning
/// build-script leaf's feature in -reactor builds and never in base builds.
pub const Reactor_Umbrella_Forward: &[(&str, &str)] =
	&[("MountainComposition", "Reactor")];

/// The presentation order of Mountain features for diagnostics/reporting
/// (`Manifest::REPORT_ORDER`, `Manifest::Reported()`): the historical DebugREPL
/// `gates` wire order (DebugREPL first), then the four opt-in host features
/// that order never listed (`FeatureCore`, `PluginFS`, `TauriProfileACL`,
/// `TauriUpdater`). It references
/// registry IDs only and must be a permutation of every Mountain feature
/// (`report-order-complete` invariant).
pub const REPORT_ORDER: &[&str] = &[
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

/// Owning crate -> its authored Cargo manifest, relative to the Land root.
pub const Owner_Manifests: &[(&str, &str)] = &[
	("Mountain", "Element/Mountain/Cargo.toml"),
	("Rest", "Element/Rest/Cargo.toml"),
	("Maintain", "Element/Maintain/Cargo.toml"),
	("Air", "Element/Air/Cargo.toml"),
];

/// Every declared feature, once.
pub fn Features() -> &'static [FeatureRow] { FEATURES }

/// Every declared tier capability, once.
///
/// One authoritative capability decision per row: `Strategy` names the
/// implementation owner, `Default` names the default routing tier, and
/// `TierGate` names whether the Mountain IPC family is gated by
/// `MountainIPCInvoke`. `FeatureCore::Validate` enforces the agreement:
/// a `Mountain` default is Rust-native at the host boundary, a `Node`
/// default is the upstream TypeScript shim (or another non-native strategy),
/// a `NodeDeferred` default needs an explicit typed `TierRationale`, and
/// every `TierGate::Routed` row has exactly one
/// `TierRoutesToNode("Tier<Name>")` gate in `MountainIPCInvoke`. The
/// generated Wind `Tier.ts` defaults, the Mountain tier resolver fallback and
/// the SurfaceDescriptor `Capability`/`Tier` columns all read these rows;
/// no parallel capability table exists.
pub fn Capabilities() -> &'static [CapabilityRow] { CAPABILITIES }

/// The tier/flag to Cargo feature rows.
pub fn Tier_Feature_Rows() -> &'static [TierFeatureRow] { TIER_FEATURES }

/// Find one feature row by its ID (first match; Cargo names shared across
/// crates such as `MistDNS`/`TestStage` are distinguished by `Owner` - use
/// `Find_Feature_Of` for those).
pub fn Find_Feature(ID: &str) -> Option<&'static FeatureRow> {
	FEATURES.iter().find(|Each| Each.ID == ID)
}

/// Find one feature row by its owning crate and ID (the globally unique
/// `Owner::ID` key).
pub fn Find_Feature_Of(Owner: &str, ID: &str) -> Option<&'static FeatureRow> {
	FEATURES.iter().find(|Each| Each.Owner == Owner && Each.ID == ID)
}

/// Find one capability row by its tier name.
pub fn Find_Capability(Name: &str) -> Option<&'static CapabilityRow> {
	CAPABILITIES.iter().find(|Each| Each.Name == Name)
}

/// The Cargo features a resolved environment selects through `TIER_FEATURES`
/// and the truthy `MistDNS` flag. Order follows the rows, then `MistDNS`;
/// duplicates are dropped.
pub fn Tier_Feature_Of<'a>(
	Lookup: impl Fn(&str) -> Option<&'a str>,
) -> Vec<&'static str> {
	let mut Out: Vec<&'static str> = Vec::new();

	for Row in TIER_FEATURES {
		if Lookup(Row.Key) == Some(Row.Value) && !Out.contains(&Row.Feature) {
			Out.push(Row.Feature);
		}
	}

	if let Some(Value) = Lookup("MistDNS") {
		if Hosted::Text::Truthy::Fn(Value) && !Out.contains(&"MistDNS") {
			Out.push("MistDNS");
		}
	}

	Out
}

/// Read every owning crate's authored `[features]` names (excluding
/// `default`), keyed by owner. Used only to check registry/manifest parity.
///
/// # Errors
///
/// Returns a message naming the manifest when it cannot be read or parsed.
pub fn Read_Manifests(
	Root: &Path,
) -> Result<BBTreeMap<String, Vec<String>>, String> {
	let mut Out: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for (Owner, Relative) in Owner_Manifests {
		let At = Root.join(Relative);

		Out.insert((*Owner).to_string(), {
			let Eliminated: Vec<String> = {
				let Eliminated: toml::Value =
					toml::from_str(&Hosted::Scan::File::Text(&At).map_err(
						|Cause| format!("{}: {Cause}", At.display()),
					)?)
					.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

				Eliminated
			}
			.get("features")
			.and_then(toml::Value::as_table)
			.ok_or_else(|| {
				format!("{}: missing [features] table", At.display())
			})?
			.keys()
			.filter(|Key| Key.as_str() != "default")
			.cloned()
			.collect();

			Eliminated
		});
	}

	Ok(Out)
}

/// Every feature declared once, with its owner, domain, strategy, policy and
/// implementation. Strategy defaults to `UpstreamTypeScriptShim`; Rust-native
/// strategies are used only at host boundaries, performance paths and
/// build/control planes.
pub const FEATURES:&[FeatureRow] = &[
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

/// Every declared tier capability, once. Capability names are the tier names
/// without the `Tier` prefix; defaults and allowed values are canonical here.
pub const CAPABILITIES:&[CapabilityRow] = &[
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

		&["Layer2", "Layer3", "Layer4"],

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
