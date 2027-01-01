//! # CodegenSync::Sync::Vocabulary::WireOwner: typed per-wire IPC owner classification and stock-channel mapping
//!
//! ## Contract
//!
//! - `Rows`: the derived per-wire owner rows (`Wire`, `Class`, `Detail`) for
//!   every `Common::IPC::Channel::Enum::All()` wire and the derived stock
//!   main-process channel rows (`Channel`, `Disposition`, `Target`, `Reason`)
//!   from the Rest `channels` fact.
//! - `Fn(LandRoot, HandlerRows) -> Type<Rows>`: classifies each wire from the
//!   existing owners, in precedence order: a `Common::IPC::Channel::Route::
//!   DisabledWire` row -> `Disabled` (Detail = the typed reason); `cocoon:` ->
//!   `CocoonBridge`; the Tauri invoke entry wire `MountainIPCInvoke` ->
//!   `MountainHandler`; a `HandlerRegistry` row -> `MountainHandler`; the first
//!   matching `MountainIPCInvoke` dispatch arm (tier gates evaluated against
//!   the FeatureCore `Tier*` capability defaults) -> `NodeTier` when the arm
//!   forwards to Cocoon, `CocoonBridge` when it calls Cocoon, else
//!   `MountainPrefixArm`; every other wire is `Unimplemented`.
//! - `MUST` fail generation (and therefore `Maintain Codegen Sync --Check`,
//!   `Maintain Gate` and `Maintain Build`) when any wire is `Unimplemented` or
//!   when a Rest stock channel is neither a Land wire domain, an
//!   `Common::IPC::Channel::Route::Alias` key nor a typed disable row in
//!   `Common::IPC::Channel::Route::StockChannel`. A wire listed in
//!   `Common::IPC::Channel::Route::DisabledWire` is `Disabled` with the row's
//!   typed reason (no hand arm exists for it); an ack-only no-op dispatch arm
//!   (a body that only answers `Discard::Ack` with no host action) is refused
//!   for every wire, as is an unknown wire, an unknown disable reason or a
//!   typed disable row that a hand dispatch arm still duplicates.
//! - `State_Changing_Notifications(LandRoot)`: derives the state-changing
//!   notification method set from the GenericNotification dispatcher arms whose
//!   handler result propagates (`Notification::StateChanging`/`Degraded`) plus
//!   the secret-mutating Secrets effect arms that have a generated RPC method
//!   row (`Derived::Protocol`); emitted as `STATE_CHANGING_NOTIFICATIONS`.
//! - `Native_Host_Methods(LandRoot)`: derives one row per upstream
//!   `ICommonNativeHostService` method from the Rest `schemas` fact (interface
//!   members plus transitive `Extends`) and the Mountain `NativeHost::Router`
//!   `Compositional::Lookup!` routes; a method with no router arm is
//!   `Unimplemented` and fails generation.
//! - `MUST` derive the arm facts structurally from the Mountain dispatcher
//!   token stream (`proc_macro2`), the handler facts from the existing
//!   `DeriveHandler` rows, the stock channels from the Rest `channels` fact and
//!   the tier defaults from the FeatureCore capability registry; no
//!   hand-maintained owner list exists.
//!
//! ## Limits
//!
//! - Classifies dispatch ownership statically; it does not execute a handler or
//!   prove a request succeeds at runtime.
//! - A tier gate arm is evaluated against the FeatureCore capability default
//!   (`Node`/`NodeDeferred` route to Cocoon); runtime environment overrides are
//!   a runtime routing concern, not a static owner.

#[path = "WireOwner/Constants.rs"]
pub mod Constants;

#[path = "WireOwner/Fn.rs"]
pub mod Fn;

#[path = "WireOwner/Render.rs"]
pub mod Render;

/// One derived per-wire owner row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct WireRow {
	/// The Common IPC wire string.
	pub Wire: String,

	/// The owner class (`MountainHandler`, `MountainPrefixArm`, `NodeTier`,
	/// `CocoonBridge`, `Disabled` or `Unimplemented`).
	pub Class: &'static str,

	/// The owning handler, prefix arm, tier gate or bridge evidence.
	pub Detail: String,
}

/// One derived stock main-process channel mapping row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct StockRow {
	/// The upstream `registerChannel` channel id.
	pub Channel: String,

	/// `Mapped` when a Land wire domain or route alias owns the channel, or
	/// `Disabled` when an explicit typed disable row owns it.
	pub Disposition: &'static str,

	/// The Land wire domain (or alias target) for a `Mapped` row, empty
	/// otherwise.
	pub Target: String,

	/// The typed disable reason for a `Disabled` row, empty otherwise.
	pub Reason: String,
}

/// One derived upstream nativeHost HostBoundaryIPC method row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct NativeHostRow {
	/// The nativeHost wire string (`nativeHost:<method>`).
	pub Wire: String,

	/// The upstream `ICommonNativeHostService` method name.
	pub Method: String,

	/// The owner class (`MountainHandler` when the Mountain
	/// `NativeHost::Router` routes the wire, else `Unimplemented`).
	pub Class: &'static str,

	/// The owning router evidence.
	pub Detail: String,
}

/// One derived state-changing notification method row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct NotificationRow {
	/// The notification method name.
	pub Method: String,

	/// The deriving owner evidence (`GenericNotification` dispatcher result
	/// signature or `SecretsEffect` + generated RPC method row).
	pub Evidence: String,
}

/// Every derived wire-owner, stock-channel, nativeHost-method and notification
/// row.
#[derive(Debug, Clone, Default)]
pub struct Rows {
	/// One row per Common IPC wire, in registry order.
	pub Wires: Vec<WireRow>,

	/// One row per distinct Rest stock channel id, sorted by channel.
	pub Stock: Vec<StockRow>,

	/// One row per upstream `ICommonNativeHostService` method, sorted by
	/// method.
	pub NativeHost: Vec<NativeHostRow>,

	/// One row per state-changing notification method, sorted by method.
	pub Notifications: Vec<NotificationRow>,
}

/// The canonical class labels in gate order.
pub const CLASSES: &[&str] = &[
	"MountainHandler",
	"MountainPrefixArm",
	"NodeTier",
	"CocoonBridge",
	"Disabled",
	"Unimplemented",
];

/// The typed disable reasons accepted by `Route::StockChannel`.
pub const DISABLE_REASONS: &[&str] = &[
	"AgentHostAbsent",
	"ElectronMainOnly",
	"NoLandBackend",
	"PtyHostServerOnly",
	"RemoteServerOnly",
	"RemoteTunnelDisabled",
	"SecondInstanceNodeIPC",
	"SharedProcessOnly",
	"TestFixture",
];

/// The typed disable reasons accepted by `Route::DisabledWire`.
pub const WIRE_DISABLE_REASONS: &[&str] = &[
	"ClientOwnedDispose",
	"NoEmbeddedBrowserView",
	"NoMeteredConnectionHost",
	"NoUpdateBackingFeed",
	"RendererOwnedCommandRegistry",
	"RendererOwnedNotification",
	"RendererOwnedSelection",
];
