//! # FeatureCore::Model: the typed feature, capability, snapshot and conformance rows
//!
//! ## Contract
//!
//! - One vocabulary for every build/flavor: `FeatureRow` (a declared Cargo or
//!   tier feature with its owner, domain, strategy, requirements, non-reactor
//!   and reactor implementations, availability, policy, test hooks and
//!   provenance), `CapabilityRow` (a tier capability and its allowed values),
//!   `FeatureSnapshot` (one profile/flavor's resolved capability and feature
//!   state), `SnapshotFeature` and `ConformanceHook`.
//! - `Strategy` defaults to `UpstreamTypeScriptShim`: upstream VS Code
//!   TypeScript compiled through Rest/Sky/Wind behind a thin shim is the
//!   default implementation; Rust-native strategies are reserved for the host
//!   boundary and measured performance paths.
//! - `Availability` is the one runtime/diagnostic vocabulary: `Native`,
//!   `Reactor`, `Legacy`, `Echo`, `UpstreamShim`, `Extension`, `Cocoon`,
//!   `Unavailable`, `Degraded`.
//! - `Shell`, `Workbench`, `Transport` and `Variant` are profile descriptor
//!   labels copied from the route tables. `Shell="Electron"`,
//!   `Workbench="Desktop"`, `Transport="ElectronIPC"` and `Variant="Electron"`
//!   are legacy Electron-compat shim labels on Tauri: the package is a
//!   Tauri-built Mountain binary, Wind installs Electron globals over Tauri,
//!   Rest polyfills `ipcRenderer`/`process`, and Sky's Electron layout uses
//!   Tauri events. No profile runs Electron. `Electron_Compatibility` and
//!   `Runtime_Classification` carry this note into every emitted artifact.
//! - The owned `FeatureDef`/`CapabilityDef`/`Core` shapes are the serializable
//!   projection of the `&'static` registry rows; `Core` is the typed output of
//!   the `Maintain.FeatureCore` derivation domain.
//!
//! ## Limits
//!
//! - Holds data and key helpers only; `Registry` owns the declarations,
//!   `Resolve` owns profile resolution, `Render` owns artifact text and
//!   `Validate` owns invariant decisions.

/// Validates one FeatureDef row: ID is required.
pub fn Validate_FeatureDef(Body: &FeatureDef) -> Result<(), String> {

	if Body.ID.trim().is_empty() {
		return Err(String::from("FeatureCoreFeatureDef: ID is required"));
	}

	Ok(())
}

// Canonical FeatureCoreFeatureDef Container kind (`Body = FeatureDef`).
Carrier::Define_Container_Kind!(
	FeatureDefKind,

	"FeatureCoreFeatureDef",

	FeatureDef,

	Columns = [
		"ID",

		"Owner",

		"Domain",

		"Strategy",

		"Requires",

		"NonReactor",

		"Reactor",

		"Hosts",

		"Workbenches",

		"ExtensionHosts",

		"Transports",

		"Tiers",

		"Profiles",

		"Flavors",

		"Policy",

		"TestHooks",

		"Provenance",

		"Summary"
	],

	Validate = Validate_FeatureDef
);

/// Canonical Container row for one FeatureDef.
pub type FeatureDefContainer = Carrier::Row<FeatureDefKind>;

impl FeatureDef {

	/// Wraps this FeatureDef row as one canonical Container row.
	pub fn As_Container(&self) -> FeatureDefContainer {
		FeatureDefContainer::From_Body(
			format!("FeatureCoreFeatureDef:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one CapabilityDef row: ID is required.
pub fn Validate_CapabilityDef(Body: &CapabilityDef) -> Result<(), String> {

	if Body.ID.trim().is_empty() {
		return Err(String::from("FeatureCoreCapabilityDef: ID is required"));
	}

	Ok(())
}

// Canonical FeatureCoreCapabilityDef Container kind (`Body = CapabilityDef`).
Carrier::Define_Container_Kind!(
	CapabilityDefKind,

	"FeatureCoreCapabilityDef",

	CapabilityDef,

	Columns = [
		"ID",

		"Name",

		"Domain",

		"Default",

		"Values",

		"Defines",

		"Strategy",

		"TierGate",

		"TierRationale",

		"NonReactor",

		"Reactor",

		"TestHooks",

		"Summary"
	],

	Validate = Validate_CapabilityDef
);

/// Canonical Container row for one CapabilityDef.
pub type CapabilityDefContainer = Carrier::Row<CapabilityDefKind>;

impl CapabilityDef {

	/// Wraps this CapabilityDef row as one canonical Container row.
	pub fn As_Container(&self) -> CapabilityDefContainer {
		CapabilityDefContainer::From_Body(
			format!("FeatureCoreCapabilityDef:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one SnapshotFeature row: ID is required.
pub fn Validate_SnapshotFeature(Body: &SnapshotFeature) -> Result<(), String> {

	if Body.ID.trim().is_empty() {
		return Err(String::from("FeatureCoreSnapshotFeature: ID is required"));
	}

	Ok(())
}

// Canonical FeatureCoreSnapshotFeature Container kind (`Body =
// SnapshotFeature`).
Carrier::Define_Container_Kind!(
	SnapshotFeatureKind,

	"FeatureCoreSnapshotFeature",

	SnapshotFeature,

	Columns = [
		"ID",

		"Owner",

		"Enabled",

		"Reachable",

		"Strategy",

		"Availability",

		"Implementation",

		"Reason"
	],

	Validate = Validate_SnapshotFeature
);

/// Canonical Container row for one SnapshotFeature.
pub type SnapshotFeatureContainer = Carrier::Row<SnapshotFeatureKind>;

impl SnapshotFeature {

	/// Wraps this SnapshotFeature row as one canonical Container row.
	pub fn As_Container(&self) -> SnapshotFeatureContainer {
		SnapshotFeatureContainer::From_Body(
			format!("FeatureCoreSnapshotFeature:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one ConformanceHook row: Family is required.
pub fn Validate_ConformanceHook(Body: &ConformanceHook) -> Result<(), String> {

	if Body.Family.trim().is_empty() {
		return Err(String::from(
			"FeatureCoreConformanceHook: Family is required",
		));
	}

	Ok(())
}

// Canonical FeatureCoreConformanceHook Container kind (`Body =
// ConformanceHook`).
Carrier::Define_Container_Kind!(
	ConformanceHookKind,

	"FeatureCoreConformanceHook",

	ConformanceHook,

	Columns = ["Feature", "Family", "Availability", "NonReactor", "Reactor"],

	Validate = Validate_ConformanceHook
);

/// Canonical Container row for one ConformanceHook.
pub type ConformanceHookContainer = Carrier::Row<ConformanceHookKind>;

impl ConformanceHook {

	/// Wraps this ConformanceHook row as one canonical Container row.
	pub fn As_Container(&self) -> ConformanceHookContainer {
		ConformanceHookContainer::From_Body(
			format!("FeatureCoreConformanceHook:{}", self.Family),

			self.clone(),
		)
	}
}

/// Validates one FeatureSnapshot row: Schema is required.
pub fn Validate_FeatureSnapshot(Body: &FeatureSnapshot) -> Result<(), String> {

	if Body.Schema.trim().is_empty() {
		return Err(String::from(
			"FeatureCoreFeatureSnapshot: Schema is required",
		));
	}

	Ok(())
}

// Canonical FeatureCoreFeatureSnapshot Container kind (`Body =
// FeatureSnapshot`).
Carrier::Define_Container_Kind!(
	FeatureSnapshotKind,

	"FeatureCoreFeatureSnapshot",

	FeatureSnapshot,

	Columns = [
		"Schema",

		"Profile",

		"Base",

		"Flavor",

		"Shell",

		"Workbench",

		"ExtensionHost",

		"Transport",

		"Classification",

		"Reactor",

		"CargoProfile",

		"CargoFeatures",

		"ProfileFeatures",

		"DerivedFeatures",

		"Capabilities",

		"Defines",

		"Features",

		"Conformance"
	],

	Validate = Validate_FeatureSnapshot
);

/// Canonical Container row for one FeatureSnapshot.
pub type FeatureSnapshotContainer = Carrier::Row<FeatureSnapshotKind>;

impl FeatureSnapshot {

	/// Wraps this FeatureSnapshot row as one canonical Container row.
	pub fn As_Container(&self) -> FeatureSnapshotContainer {
		FeatureSnapshotContainer::From_Body(
			format!("FeatureCoreFeatureSnapshot:{}", self.Schema),

			self.clone(),
		)
	}
}

/// Validates one InvariantRow row: ID is required.
pub fn Validate_InvariantRow(Body: &InvariantRow) -> Result<(), String> {

	if Body.ID.trim().is_empty() {
		return Err(String::from("FeatureCoreInvariantRow: ID is required"));
	}

	Ok(())
}

// Canonical FeatureCoreInvariantRow Container kind (`Body = InvariantRow`).
Carrier::Define_Container_Kind!(
	InvariantRowKind,

	"FeatureCoreInvariantRow",

	InvariantRow,

	Columns = ["ID", "Ok", "Detail"],

	Validate = Validate_InvariantRow
);

/// Canonical Container row for one InvariantRow.
pub type InvariantRowContainer = Carrier::Row<InvariantRowKind>;

impl InvariantRow {

	/// Wraps this InvariantRow row as one canonical Container row.
	pub fn As_Container(&self) -> InvariantRowContainer {
		InvariantRowContainer::From_Body(
			format!("FeatureCoreInvariantRow:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one GapRow row: ID is required.
pub fn Validate_GapRow(Body: &GapRow) -> Result<(), String> {

	if Body.ID.trim().is_empty() {
		return Err(String::from("FeatureCoreGapRow: ID is required"));
	}

	Ok(())
}

// Canonical FeatureCoreGapRow Container kind (`Body = GapRow`).
Carrier::Define_Container_Kind!(
	GapRowKind,

	"FeatureCoreGapRow",

	GapRow,

	Columns = ["ID", "Detail"],

	Validate = Validate_GapRow
);

/// Canonical Container row for one GapRow.
pub type GapRowContainer = Carrier::Row<GapRowKind>;

impl GapRow {

	/// Wraps this GapRow row as one canonical Container row.
	pub fn As_Container(&self) -> GapRowContainer {
		GapRowContainer::From_Body(
			format!("FeatureCoreGapRow:{}", self.ID),

			self.clone(),
		)
	}
}

// Canonical FeatureCoreCountsRow Container kind (`Body = CountsRow`).
Carrier::Define_Container_Kind!(
	CountsRowKind,

	"FeatureCoreCountsRow",

	CountsRow,

	Columns = [
		"Profiles",

		"Features",

		"Capabilities",

		"ReactorProfiles",

		"EnabledFeatures",

		"NativeStrategies",

		"UpstreamShimStrategies"
	]
);

/// Canonical Container row for one CountsRow.
pub type CountsRowContainer = Carrier::Row<CountsRowKind>;

impl CountsRow {

	/// Wraps this CountsRow row as one canonical Container row.
	pub fn As_Container(&self) -> CountsRowContainer {
		CountsRowContainer::From_Body(
			format!("FeatureCoreCountsRow:{}", self.Profiles),

			self.clone(),
		)
	}
}

/// Validates one Core row: Schema is required.
pub fn Validate_Core(Body: &Core) -> Result<(), String> {

	if Body.Schema.trim().is_empty() {
		return Err(String::from("FeatureCoreCore: Schema is required"));
	}

	Ok(())
}

// Canonical FeatureCoreCore Container kind (`Body = Core`).
Carrier::Define_Container_Kind!(
	CoreKind,

	"FeatureCoreCore",

	Core,

	Columns = [
		"Schema",

		"Version",

		"Domain",

		"Classification",

		"Features",

		"Capabilities",

		"Profiles",

		"Invariants",

		"Gaps",

		"Counts",

		"Digest"
	],

	Validate = Validate_Core
);

/// Canonical Container row for one Core.
pub type CoreContainer = Carrier::Row<CoreKind>;

impl Core {

	/// Wraps this Core row as one canonical Container row.
	pub fn As_Container(&self) -> CoreContainer {
		CoreContainer::From_Body(
			format!("FeatureCoreCore:{}", self.Schema),

			self.clone(),
		)
	}
}

/// Validates one FeatureRow row: ID is required.
pub fn Validate_FeatureRow(Body: &FeatureRow) -> Result<(), String> {

	if Body.ID.trim().is_empty() {
		return Err(String::from("FeatureCoreFeatureRow: ID is required"));
	}

	Ok(())
}

// Canonical FeatureCoreFeatureRow Container kind (`Body = FeatureRow`).
Carrier::Define_Container_Kind!(
	FeatureRowKind,

	"FeatureCoreFeatureRow",

	FeatureRow,

	Columns = [
		"ID",

		"Owner",

		"Domain",

		"Strategy",

		"Requires",

		"NonReactor",

		"Reactor",

		"Hosts",

		"Workbenches",

		"ExtensionHosts",

		"Transports",

		"Tiers",

		"Profiles",

		"Flavors",

		"Policy",

		"TestHooks",

		"Provenance",

		"Summary"
	],

	Validate = Validate_FeatureRow
);

/// Canonical Container row for one FeatureRow.
pub type FeatureRowContainer = Carrier::Row<FeatureRowKind>;

impl FeatureRow {

	/// Wraps this FeatureRow row as one canonical Container row.
	pub fn As_Container(&self) -> FeatureRowContainer {
		FeatureRowContainer::From_Body(
			format!("FeatureCoreFeatureRow:{}", self.ID),

			self.clone(),
		)
	}
}

/// Validates one CapabilityRow row: Name is required.
pub fn Validate_CapabilityRow(Body: &CapabilityRow) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from("FeatureCoreCapabilityRow: Name is required"));
	}

	Ok(())
}

// Canonical FeatureCoreCapabilityRow Container kind (`Body = CapabilityRow`).
Carrier::Define_Container_Kind!(
	CapabilityRowKind,

	"FeatureCoreCapabilityRow",

	CapabilityRow,

	Columns = [
		"Name",

		"Domain",

		"Default",

		"Values",

		"Strategy",

		"TierGate",

		"TierRationale",

		"NonReactor",

		"Reactor",

		"TestHooks",

		"Summary"
	],

	Validate = Validate_CapabilityRow
);

/// Canonical Container row for one CapabilityRow.
pub type CapabilityRowContainer = Carrier::Row<CapabilityRowKind>;

impl CapabilityRow {

	/// Wraps this CapabilityRow row as one canonical Container row.
	pub fn As_Container(&self) -> CapabilityRowContainer {
		CapabilityRowContainer::From_Body(
			format!("FeatureCoreCapabilityRow:{}", self.Name),

			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;

use serde::{Deserialize, Serialize};

/// The default non-reactor implementation: upstream VS Code TypeScript
/// compiled through Rest/Sky/Wind behind a thin shim.
pub const Shim_Non_Reactor: &str = "Upstream VS Code TypeScript compiled through Rest/Sky/Wind behind a thin shim";

/// The default reactor implementation when no dedicated reactor slice exists:
/// the same upstream TypeScript shim.
pub const Shim_Reactor: &str =
	"Same upstream TypeScript shim; no dedicated reactor slice";

/// Non-reactor implementation of a host-boundary feature.
pub const Host_Non_Reactor: &str =
	"Upstream VS Code TypeScript shim over the Rust-native host boundary";

/// Reactor implementation of a host-boundary feature: the reactor slice
/// replaces the legacy Rust host path; the upstream TypeScript shim is
/// unchanged.
pub const Host_Reactor: &str = "Rust-native reactor slice at the host boundary; upstream TypeScript shim unchanged";

/// Classification of the legacy Electron-compat profiles: `Electron` shell,
/// `Desktop` workbench, `ElectronIPC` transport and `Electron` variant are
/// compatibility labels for a Tauri-built Mountain package, not a live
/// Electron runtime.
pub const Electron_Compatibility: &str = "legacy Electron-compat shim on Tauri: Tauri-built Mountain package with Electron-shaped shims (Wind installs Electron globals over Tauri, Rest polyfills ipcRenderer/process, Sky Electron layout uses Tauri events); no Electron runtime is used";

/// Runtime classification of the whole feature core: every generated profile
/// is a Tauri, Rest or headless build; the Electron-named descriptor labels
/// are legacy compatibility labels on Tauri and never a live Electron runtime.
pub const Runtime_Classification: &str = "All 96 profiles are Tauri, Rest or headless builds; Shell=Electron, Workbench=Desktop, Transport=ElectronIPC and Variant=Electron are legacy Electron-compat shim labels on Tauri (Tauri-built Mountain package with Electron-shaped shims); no profile runs Electron";

/// The implementation strategy of one feature or capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Strategy {

	/// Default: upstream VS Code TypeScript compiled through Rest/Sky/Wind
	/// behind a thin shim.
	UpstreamTypeScriptShim,

	/// Rust-native implementation at a host boundary (filesystem, IPC, PTY,
	/// process, storage, OS keychain).
	RustNativeHostBoundary,

	/// Rust-native implementation for a measured performance path.
	RustNativePerformance,

	/// Cocoon extension-host runtime.
	Cocoon,

	/// Extension-contributed implementation.
	Extension,

	/// Tauri command surface.
	TauriCommand,

	/// Operating-system facility.
	OS,
}

impl Strategy {

	/// The canonical default strategy: upstream TypeScript shim.
	pub const DEFAULT: Strategy = Strategy::UpstreamTypeScriptShim;

	/// Stable kebab-case key used in JSON artifacts and generated tables.
	pub fn Key(&self) -> &'static str {
		match self {
			Strategy::UpstreamTypeScriptShim => "upstream-typescript-shim",

			Strategy::RustNativeHostBoundary => "rust-native-host-boundary",

			Strategy::RustNativePerformance => "rust-native-performance",

			Strategy::Cocoon => "cocoon",

			Strategy::Extension => "extension",

			Strategy::TauriCommand => "tauri-command",

			Strategy::OS => "os",
		}
	}

	/// Whether this strategy is Rust-native (host boundary or performance).
	pub fn Is_Native(&self) -> bool {
		matches!(
			self,

			Strategy::RustNativeHostBoundary
				| Strategy::RustNativePerformance
				| Strategy::TauriCommand
				| Strategy::OS
		)
	}
}

/// How the capability's workbench IPC channel family is gated at the host
/// boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TierGate {

	/// No workbench IPC channel family is gated by this capability.
	Unrouted,

	/// `MountainIPCInvoke` routes the channel family to Cocoon when the
	/// resolved tier is `Node`; `MountainIPCInvoke` carries one
	/// `TierRoutesToNode("Tier<Name>")` gate for it.
	Routed,

	/// The channel family is served natively on Mountain even when a `Node`
	/// override is set (native-only serving, no Cocoon forward gate).
	PinnedNative,

	/// The channel family is owned by the stock TypeScript/Node service
	/// (Cocoon/external) and has no Mountain tier gate.
	External,
}

impl TierGate {

	/// Stable key used in diagnostics and generated tables.
	pub fn Key(&self) -> &'static str {
		match self {
			TierGate::Unrouted => "unrouted",

			TierGate::Routed => "routed",

			TierGate::PinnedNative => "pinned-native",

			TierGate::External => "external",
		}
	}
}

/// The selection policy of one feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Policy {

	/// A member of the owning crate's `default` feature set.
	Default,

	/// Explicit `--features`/`CargoFeatures` opt-in.
	OptIn,

	/// A route gate selected by the generated profile composer.
	Route,

	/// A `Reactor*` migration slice selected by `-reactor` profiles or an
	/// explicit opt-in.
	Reactor,

	/// The `ReactorBackend` umbrella.
	ReactorUmbrella,

	/// A build-script-only gate with no runtime dependency.
	BuildOnly,

	/// The debug `DevLog` gate.
	DevLog,
}

impl Policy {

	/// Stable key used in the matrix and generated tables.
	pub fn Key(&self) -> &'static str {
		match self {
			Policy::Default => "Default",

			Policy::OptIn => "OptIn",

			Policy::Route => "Route",

			Policy::Reactor => "Reactor",

			Policy::ReactorUmbrella => "ReactorUmbrella",

			Policy::BuildOnly => "BuildOnly",

			Policy::DevLog => "DevLog",
		}
	}

	/// The `FeatureMatrix` category spelling for this policy.
	pub fn Category(&self) -> &'static str {
		match self {
			Policy::Default => "Default",

			Policy::OptIn => "OptIn",

			Policy::Route => "Route",

			Policy::Reactor => "Reactor",

			Policy::ReactorUmbrella => "ReactorUmbrella",

			Policy::BuildOnly => "BuildOnly",

			Policy::DevLog => "DevLog",
		}
	}
}

/// The canonical availability vocabulary shared by snapshots, generated
/// runtime tables, diagnostics and conformance. One enum only: the typed
/// vocabulary lives in `Common::Domain::FeatureAvailability` so Maintain
/// and Mountain share it.
pub use Common::Domain::FeatureAvailability::Availability::Availability;

/// Serialize `Availability` as its canonical `Key()` spelling (the Common enum
/// carries no serde derive so the shared vocabulary stays dependency-light).
mod Availability_Serde {
	use serde::{Deserialize, Deserializer, Serializer};

	use super::Availability;

	pub fn serialize<S: Serializer>(
		Value: &Availability,

		Serializer: S,
	) -> Result<S::Ok, S::Error> {
		Serializer.serialize_str(Value.Key())
	}

	pub fn deserialize<'de, D: Deserializer<'de>>(
		Deserializer: D,
	) -> Result<Availability, D::Error> {
		let Text = String::deserialize(Deserializer)?;

		Availability::Parse(&Text).ok_or_else(|| {
			<D::Error as serde::de::Error>::custom(format!(
				"unknown availability `{Text}`"
			))
		})
	}
}

/// One declared feature: the canonical registry row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeatureRow {

	/// Stable feature ID (the Cargo feature name, or a core-only ID).
	pub ID: &'static str,

	/// Owning crate (`Mountain`, `Rest`, `Maintain`, `Air`).
	pub Owner: &'static str,

	/// Functional domain (`Route`, `Reactor`, `Transport`, `Host`, ...).
	pub Domain: &'static str,

	/// Implementation strategy; default `UpstreamTypeScriptShim`.
	pub Strategy: Strategy,

	/// Feature or capability IDs this feature requires.
	pub Requires: &'static [&'static str],

	/// Non-reactor implementation description/reference.
	pub NonReactor: &'static str,

	/// Reactor implementation description/reference.
	pub Reactor: &'static str,

	/// Available shells (empty = any).
	pub Hosts: &'static [&'static str],

	/// Available workbench kinds (empty = any).
	pub Workbenches: &'static [&'static str],

	/// Available extension-host kinds (empty = any).
	pub ExtensionHosts: &'static [&'static str],

	/// Available transports (empty = any).
	pub Transports: &'static [&'static str],

	/// Required tier capability values written `Capability=Value` (all must
	/// match; empty = none).
	pub Tiers: &'static [&'static str],

	/// Explicit generated profile names (base name without `-reactor`;
	/// empty = any).
	pub Profiles: &'static [&'static str],

	/// Explicit product flavors (empty = any).
	pub Flavors: &'static [&'static str],

	/// Default/opt-in selection policy.
	pub Policy: Policy,

	/// Conformance/test hook families that cover this feature.
	pub TestHooks: &'static [&'static str],

	/// Provenance owner (source of truth for this row).
	pub Provenance: &'static str,

	/// Short human summary.
	pub Summary: &'static str,
}

impl FeatureRow {

	/// An empty opt-in feature row with the default upstream TS shim
	/// strategy; the `New` constructor fills the identity fields.
	pub const DEFAULT: Self = FeatureRow {
		ID: "",

		Owner: "Mountain",

		Domain: "Feature",

		Strategy: Strategy::UpstreamTypeScriptShim,

		Requires: &[],

		NonReactor: Shim_Non_Reactor,

		Reactor: Shim_Reactor,

		Hosts: &[],

		Workbenches: &[],

		ExtensionHosts: &[],

		Transports: &[],

		Tiers: &[],

		Profiles: &[],

		Flavors: &[],

		Policy: Policy::OptIn,

		TestHooks: &["feature-core-conformance"],

		Provenance: "FeatureCore.Registry",

		Summary: "",
	};

	/// Construct a feature row with the default upstream TS shim strategy.
	pub const fn New(
		ID: &'static str,

		Owner: &'static str,

		Domain: &'static str,

		Strategy: Strategy,

		Policy: Policy,

		Summary: &'static str,
	) -> Self {
		FeatureRow {
			ID,

			Owner,

			Domain,

			Strategy,

			Requires: &[],

			NonReactor: Shim_Non_Reactor,

			Reactor: Shim_Reactor,

			Hosts: &[],

			Workbenches: &[],

			ExtensionHosts: &[],

			Transports: &[],

			Tiers: &[],

			Profiles: &[],

			Flavors: &[],

			Policy,

			TestHooks: &["feature-core-conformance"],

			Provenance: "FeatureCore.Registry",

			Summary,
		}
	}

	pub const fn Requires(mut self, Value: &'static [&'static str]) -> Self {
		self.Requires = Value;

		self
	}

	pub const fn Impl(
		mut self,

		Non_Reactor: &'static str,

		Reactor: &'static str,
	) -> Self {
		self.NonReactor = Non_Reactor;

		self.Reactor = Reactor;

		self
	}

	pub const fn Hosts(mut self, Value: &'static [&'static str]) -> Self {
		self.Hosts = Value;

		self
	}

	pub const fn Workbenches(mut self, Value: &'static [&'static str]) -> Self {
		self.Workbenches = Value;

		self
	}

	pub const fn ExtensionHosts(
		mut self,

		Value: &'static [&'static str],
	) -> Self {
		self.ExtensionHosts = Value;

		self
	}

	pub const fn Transports(mut self, Value: &'static [&'static str]) -> Self {
		self.Transports = Value;

		self
	}

	pub const fn Tiers(mut self, Value: &'static [&'static str]) -> Self {
		self.Tiers = Value;

		self
	}

	pub const fn Profiles(mut self, Value: &'static [&'static str]) -> Self {
		self.Profiles = Value;

		self
	}

	pub const fn Flavors(mut self, Value: &'static [&'static str]) -> Self {
		self.Flavors = Value;

		self
	}

	pub const fn Hooks(mut self, Value: &'static [&'static str]) -> Self {
		self.TestHooks = Value;

		self
	}
}

/// One declared tier capability: the canonical registry row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CapabilityRow {

	/// Tier capability name (the `Tier<Name>` environment key without the
	/// `Tier` prefix).
	pub Name: &'static str,

	/// Functional domain (`Transport`, `Host`, `Workbench`, `ExtensionHost`).
	pub Domain: &'static str,

	/// Default value (one of `Values`).
	pub Default: &'static str,

	/// Allowed values.
	pub Values: &'static [&'static str],

	/// Implementation strategy; default `UpstreamTypeScriptShim`.
	pub Strategy: Strategy,

	/// Workbench IPC family routing gate; default `TierGate::Unrouted`.
	pub TierGate: TierGate,

	/// Explicit typed rationale for a tier default that differs from the
	/// strategy's routing expectation; empty when the default and strategy
	/// agree. `FeatureCore::Validate` requires a non-empty rationale for every
	/// `NodeDeferred` default and for every Mountain/Node mismatch.
	pub TierRationale: &'static str,

	/// Non-reactor implementation description/reference.
	pub NonReactor: &'static str,

	/// Reactor implementation description/reference.
	pub Reactor: &'static str,

	/// Conformance/test hook families that cover this capability.
	pub TestHooks: &'static [&'static str],

	/// Short human summary.
	pub Summary: &'static str,
}

impl CapabilityRow {

	/// An empty capability row with the default upstream TS shim strategy.
	pub const DEFAULT: Self = CapabilityRow {
		Name: "",

		Domain: "Workbench",

		Default: "",

		Values: &[],

		Strategy: Strategy::UpstreamTypeScriptShim,

		TierGate: TierGate::Unrouted,

		TierRationale: "",

		NonReactor: Shim_Non_Reactor,

		Reactor: Shim_Reactor,

		TestHooks: &["feature-core-conformance"],

		Summary: "",
	};

	/// Construct a capability row with the default upstream TS shim strategy.
	pub const fn New(
		Name: &'static str,

		Domain: &'static str,

		Default: &'static str,

		Values: &'static [&'static str],

		Summary: &'static str,
	) -> Self {
		CapabilityRow {
			Name,

			Domain,

			Default,

			Values,

			Strategy: Strategy::UpstreamTypeScriptShim,

			TierGate: TierGate::Unrouted,

			TierRationale: "",

			NonReactor: Shim_Non_Reactor,

			Reactor: Shim_Reactor,

			TestHooks: &["feature-core-conformance"],

			Summary,
		}
	}

	pub const fn Strategy(mut self, Value: Strategy) -> Self {
		self.Strategy = Value;

		self
	}

	pub const fn Tier_Gate(mut self, Value: TierGate) -> Self {
		self.TierGate = Value;

		self
	}

	pub const fn Tier_Rationale(mut self, Value: &'static str) -> Self {
		self.TierRationale = Value;

		self
	}

	pub const fn Impl(
		mut self,

		Non_Reactor: &'static str,

		Reactor: &'static str,
	) -> Self {
		self.NonReactor = Non_Reactor;

		self.Reactor = Reactor;

		self
	}

	pub const fn Hooks(mut self, Value: &'static [&'static str]) -> Self {
		self.TestHooks = Value;

		self
	}
}

/// The stable ID of one capability row (`Tier.<Name>`).
pub fn Capability_ID(Name: &str) -> String { format!("Tier.{Name}") }

/// The build-time defines of one capability row, in canonical order.
pub fn Capability_Defines(Name: &str) -> Vec<String> {

	vec![format!("__LandTier_{Name}__"), format!("import.meta.env.Tier{Name}")]
}

/// The serializable owned projection of one `FeatureRow`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeatureDef {

	pub ID: String,

	pub Owner: String,

	pub Domain: String,

	pub Strategy: Strategy,

	pub Requires: Vec<String>,

	pub NonReactor: String,

	pub Reactor: String,

	pub Hosts: Vec<String>,

	pub Workbenches: Vec<String>,

	pub ExtensionHosts: Vec<String>,

	pub Transports: Vec<String>,

	pub Tiers: Vec<String>,

	pub Profiles: Vec<String>,

	pub Flavors: Vec<String>,

	pub Policy: Policy,

	pub TestHooks: Vec<String>,

	pub Provenance: String,

	pub Summary: String,
}

/// The serializable owned projection of one `CapabilityRow`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapabilityDef {

	pub ID: String,

	pub Name: String,

	pub Domain: String,

	pub Default: String,

	pub Values: Vec<String>,

	pub Defines: Vec<String>,

	pub Strategy: Strategy,

	pub TierGate: TierGate,

	pub TierRationale: String,

	pub NonReactor: String,

	pub Reactor: String,

	pub TestHooks: Vec<String>,

	pub Summary: String,
}

/// One feature's resolved state inside one profile snapshot.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SnapshotFeature {

	pub ID: String,

	pub Owner: String,

	pub Enabled: bool,

	/// Whether the feature is reachable (available) in this profile/flavor;
	/// an enabled feature is always reachable. Distinguishes a reachable
	/// opt-in that was not selected from a feature that does not apply to the
	/// flavor.
	pub Reachable: bool,

	pub Strategy: Strategy,

	#[serde(with = "Availability_Serde")]
	pub Availability: Availability,

	pub Implementation: String,

	pub Reason: String,
}

/// One conformance hook for an enabled feature in a snapshot.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConformanceHook {

	pub Feature: String,

	pub Family: String,

	#[serde(with = "Availability_Serde")]
	pub Availability: Availability,

	pub NonReactor: String,

	pub Reactor: String,
}

/// One profile/flavor's resolved feature and capability manifest.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeatureSnapshot {

	pub Schema: String,

	pub Profile: String,

	pub Base: String,

	pub Flavor: String,

	/// Shell label from the profile preset. `Electron` is the legacy
	/// Electron-compat label on Tauri, not a live Electron runtime.
	pub Shell: String,

	/// Workbench label from the profile preset. `Desktop` pairs with the
	/// legacy Electron-compat shell.
	pub Workbench: String,

	pub ExtensionHost: String,

	/// Transport label from the profile preset. `ElectronIPC` is an
	/// Electron-shaped shim over Tauri events, not Electron IPC.
	pub Transport: String,

	/// Runtime classification note. Populated with `Electron_Compatibility`
	/// for the legacy Electron-compat profiles; empty when the descriptor
	/// labels are already literal.
	pub Classification: String,

	pub Reactor: bool,

	pub CargoProfile: String,

	pub CargoFeatures: Vec<String>,

	pub ProfileFeatures: Vec<String>,

	pub DerivedFeatures: Vec<String>,

	pub Capabilities: BBTreeMap<String, String>,

	pub Defines: BBTreeMap<String, String>,

	pub Features: Vec<SnapshotFeature>,

	pub Conformance: Vec<ConformanceHook>,
}

/// One structural invariant that must hold.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct InvariantRow {

	pub ID: String,

	pub Ok: bool,

	pub Detail: String,
}

/// One non-fatal gap or follow-up.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GapRow {

	pub ID: String,

	pub Detail: String,
}

/// Summary counts of the core.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CountsRow {

	pub Profiles: usize,

	pub Features: usize,

	pub Capabilities: usize,

	pub ReactorProfiles: usize,

	pub EnabledFeatures: usize,

	pub NativeStrategies: usize,

	pub UpstreamShimStrategies: usize,
}

/// The complete unified feature core: registry + every profile snapshot +
/// invariants + conformance hooks + digest.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Core {

	pub Schema: String,

	pub Version: String,

	pub Domain: String,

	/// Runtime classification note for the whole core
	/// (`Runtime_Classification`).
	pub Classification: String,

	pub Features: Vec<FeatureDef>,

	pub Capabilities: Vec<CapabilityDef>,

	pub Profiles: Vec<FeatureSnapshot>,

	pub Invariants: Vec<InvariantRow>,

	pub Gaps: Vec<GapRow>,

	pub Counts: CountsRow,

	pub Digest: String,
}

impl Core {

	/// Whether every structural invariant holds.
	pub fn Ok(&self) -> bool { self.Invariants.iter().all(|Each| Each.Ok) }
}

/// Owned projection of one `FeatureRow`.
pub fn Feature_Def(Row: &FeatureRow) -> FeatureDef {

	let Strings = |Values: &[&str]| -> Vec<String> {
		Values.iter().map(|Each| (*Each).to_string()).collect()
	};

	FeatureDef {
		ID: Row.ID.to_string(),

		Owner: Row.Owner.to_string(),

		Domain: Row.Domain.to_string(),

		Strategy: Row.Strategy,

		Requires: Strings(Row.Requires),

		NonReactor: Row.NonReactor.to_string(),

		Reactor: Row.Reactor.to_string(),

		Hosts: Strings(Row.Hosts),

		Workbenches: Strings(Row.Workbenches),

		ExtensionHosts: Strings(Row.ExtensionHosts),

		Transports: Strings(Row.Transports),

		Tiers: Strings(Row.Tiers),

		Profiles: Strings(Row.Profiles),

		Flavors: Strings(Row.Flavors),

		Policy: Row.Policy,

		TestHooks: Strings(Row.TestHooks),

		Provenance: Row.Provenance.to_string(),

		Summary: Row.Summary.to_string(),
	}
}

/// Owned projection of one `CapabilityRow`.
pub fn Capability_Def(Row: &CapabilityRow) -> CapabilityDef {

	CapabilityDef {
		ID: Capability_ID(Row.Name),

		Name: Row.Name.to_string(),

		Domain: Row.Domain.to_string(),

		Default: Row.Default.to_string(),

		Values: Row.Values.iter().map(|Each| (*Each).to_string()).collect(),

		Defines: Capability_Defines(Row.Name),

		Strategy: Row.Strategy,

		TierGate: Row.TierGate,

		TierRationale: Row.TierRationale.to_string(),

		NonReactor: Row.NonReactor.to_string(),

		Reactor: Row.Reactor.to_string(),

		TestHooks: Row
			.TestHooks
			.iter()
			.map(|Each| (*Each).to_string())
			.collect(),

		Summary: Row.Summary.to_string(),
	}
}
