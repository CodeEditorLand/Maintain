//! # FeatureCore::CapabilityPolicy: the one typed host/owner/route/tier requirement table
//!
//! ## Contract
//!
//! - `TABLE`: one requirement row per canonical `FeatureCore::Registry::Capability` row,
//!   keyed by capability name; carries the default service/plan `Host` and `Owner`, the
//!   route class `Route` and `RouteOwner`, the `RouteScope` (`EveryRoute` for the
//!   route-conditioned extension-host/server-transport/relay/WebSocket capabilities, or
//!   `LandRoute` for the stock workaround fallback on Rest-kind routes), the capability
//!   `TierGate`, and any value-specific `ValueRequirements` (service host/owner and route
//!   class/owner/reason overrides). `StrictValues` makes a route-value lookup require a
//!   listed `ValueRequirements` row; non-strict rows apply the default slot to any
//!   non-Disabled value (matching the closed value-aware policy of those capabilities).
//! - `FeatureCore::Service`, `FeatureCore::ServicePlan`, `Maintain::FeatureCore::RoutePolicy`,
//!   generated Tier/profiles/ServicePlan projections and FeatureCore tests all derive
//!   their capability host/owner/route/tier classifications from this table; the
//!   registry rows own only the declared name/domain/default/values/strategy/impls and
//!   the same `TierGate` slot is validated against this table by `CapabilityPolicy::Problems`.
//! - `Find`/`Stock_Server_Value`/`Requirement::Find_Value` are pure lookups; no second
//!   capability-classification table exists.
//!
//! ## Limits
//!
//! - Pure data and lookups only; no file reads, no writes, no environment or profile reads.
//! - Route reason text is a template with `{Name}`, `{Value}`, `{Shell}`, `{ExtensionHost}`
//!   and `{Transport}` placeholders filled by `RoutePolicy`; reasons are diagnostic only.
//!
//! ## Hierarchy
//!
//! One typed table + its row/value types and lookups: `Requirement` (table row),
//! `ValueRequirement` (value override row), `RouteScope` (route requirement),
//! `Route_Stock`/`Route_NativeGlue`/`Route_Disabled` (route class labels), `TABLE`, `Find`,
//! `Stock_Server_Value` and `Requirement::Find_Value`.

/// Route class label: the stock upstream workbench/server/extension-host owns the
/// behavior 1:1 with no Land proxy on the executed path.
pub const Route_Stock: &str = "Stock";

/// Route class label: a shared Land Rust host owner implements the boundary.
pub const Route_NativeGlue: &str = "NativeGlue";

/// Route class label: the capability is explicitly disabled with a reason.
pub const Route_Disabled: &str = "Disabled";

/// How a capability's route classification applies on Rest-kind/stock routes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteScope {
	/// The route/value requirement applies on every route (the route-conditioned
	/// extension host, server transport, gRPC relay and WebSocket capabilities).
	EveryRoute,

	/// Land routes use the route slot; Rest-kind/stock routes resolve Stock/Upstream.
	LandRoute,
}

/// One value-specific classification requirement for a capability row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueRequirement {
	pub Value: &'static str,

	/// Service/ServicePlan host classification for this value.
	pub Host: &'static str,

	/// Service/ServicePlan owner classification for this value.
	pub Owner: &'static str,

	/// RoutePolicy class for this value (on the route(s) where route classification applies).
	pub Route: &'static str,

	/// RoutePolicy owner for this value.
	pub RouteOwner: &'static str,

	/// Route reason template for this value.
	pub Reason: &'static str,
}

impl ValueRequirement {
	/// Construct one value requirement row.
	pub const fn New(
		Value: &'static str,
		Host: &'static str,
		Owner: &'static str,
		Route: &'static str,
		RouteOwner: &'static str,
		Reason: &'static str,
	) -> Self {
		ValueRequirement { Value, Host, Owner, Route, RouteOwner, Reason }
	}
}

/// One capability's host/owner/route/tier requirement slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Requirement {
	pub Name: &'static str,

	/// Service/ServicePlan host classification for the default value.
	pub Host: &'static str,

	/// Service/ServicePlan owner classification for the default value.
	pub Owner: &'static str,

	/// RoutePolicy class for the default value on Land routes (or every route when `RouteScope::EveryRoute`).
	pub Route: &'static str,

	/// RoutePolicy owner for the default value.
	pub RouteOwner: &'static str,

	/// Whether the route classification applies on every route or Land routes only.
	pub RouteScope: RouteScope,

	/// Workbench IPC family tier gate requirement (mirrors the canonical CapabilityRow.TierGate).
	pub TierGate: TierGate,

	/// Whether the route slot list is closed: a value absent from `ValueRequirements` is refused.
	pub StrictValues: bool,

	/// Value-specific requirement rows (empty when the default slot classifies every value).
	pub ValueRequirements: &'static [ValueRequirement],

	/// Route reason template for the default/effective route slot.
	pub RouteReason: &'static str,

	/// Disabled diagnostic reason template (empty falls back to the generic Disabled reason).
	pub DisabledReason: &'static str,

	/// ExtensionHost GroveWASM-specific Disabled diagnostic reason (ExtensionHost only).
	pub DisabledReasonGrove: &'static str,

	/// ExtensionHost None-specific Disabled diagnostic reason (ExtensionHost only).
	pub DisabledReasonNone: &'static str,
}

impl Requirement {
	/// Construct one requirement row with no value overrides and no disabled template.
	pub const fn New(
		Name: &'static str,
		Host: &'static str,
		Owner: &'static str,
		Route: &'static str,
		RouteOwner: &'static str,
		RouteScope: RouteScope,
	) -> Self {
		Requirement {
			Name,
			Host,
			Owner,
			Route,
			RouteOwner,
			RouteScope,
			TierGate: TierGate::Unrouted,
			StrictValues: false,
			ValueRequirements: &[],
			RouteReason: "",
			DisabledReason: "",
			DisabledReasonGrove: "",
			DisabledReasonNone: "",
		}
	}

	pub const fn Tier_Gate(mut self, Value: TierGate) -> Self {
		self.TierGate = Value;

		self
	}

	pub const fn Strict_Values(mut self, Value: bool) -> Self {
		self.StrictValues = Value;

		self
	}

	pub const fn Values(mut self, Value: &'static [ValueRequirement]) -> Self {
		self.ValueRequirements = Value;

		self
	}

	pub const fn Route_Reason(mut self, Value: &'static str) -> Self {
		self.RouteReason = Value;

		self
	}

	pub const fn Disabled_Reason(mut self, Value: &'static str) -> Self {
		self.DisabledReason = Value;

		self
	}

	pub const fn Disabled_Reason_Grove(mut self, Value: &'static str) -> Self {
		self.DisabledReasonGrove = Value;

		self
	}

	pub const fn Disabled_Reason_None(mut self, Value: &'static str) -> Self {
		self.DisabledReasonNone = Value;

		self
	}

	/// The value-specific requirement for one resolved tier value, if present.
	pub fn Find_Value(&self, Value: &str) -> Option<&ValueRequirement> {
		self.ValueRequirements.iter().find(|Each| Each.Value == Value)
	}
}

/// The one typed capability host/owner/route/tier requirement table.
pub const TABLE: &[Requirement] = &[
	Requirement::New(
		"RemoteProcedureCall",
		"RustHost",
		"Vine",
		Route_NativeGlue,
		"Vine",
		RouteScope::EveryRoute,
	)
	.Values(&[
		ValueRequirement::New("SharedMemory", "RustHost", "Mountain", Route_NativeGlue, "Vine", "Vine gRPC host boundary over route transport={Transport}"),
	])
	.Route_Reason("Vine gRPC host boundary over route transport={Transport}")
	.Disabled_Reason("route transport={Transport}: Vine gRPC relay not selected; the stock route transport serves the route"),

	Requirement::New(
		"HTTPProxy",
		"StockTSNode",
		"Wind",
		Route_Stock,
		"Wind",
		RouteScope::LandRoute,
	)
	.Route_Reason("upstream HTTP proxy shim (TierHTTPProxy={Value})"),

	Requirement::New(
		"Logger",
		"StockTSNode",
		"Mist",
		Route_Stock,
		"Mist",
		RouteScope::LandRoute,
	)
	.Route_Reason("upstream logger with Mist diagnostics owner (TierLogger={Value})"),

	Requirement::New(
		"FileSystem",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::Routed)
	.Route_Reason("Land Mountain filesystem host boundary (TierFileSystem={Value})"),

	Requirement::New(
		"FindFiles",
		"StockTSNode",
		"Sky",
		Route_Stock,
		"Sky",
		RouteScope::LandRoute,
	)
	.Route_Reason("upstream find-files shim in the Sky renderer (TierFindFiles={Value})"),

	Requirement::New(
		"Glob",
		"StockTSNode",
		"Sky",
		Route_Stock,
		"Sky",
		RouteScope::LandRoute,
	)
	.Route_Reason("upstream VS Code glob shim (TierGlob={Value})"),

	Requirement::New(
		"FileWatcher",
		"StockTSNode",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Route_Reason("Land Mountain native file watcher backend (TierFileWatcher={Value})"),

	Requirement::New(
		"SchemeAssets",
		"StockTSNode",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Route_Reason("Land Mountain serves the scheme assets on Shell={Shell} (TierSchemeAssets={Value})"),

	Requirement::New(
		"Configuration",
		"StockTSNode",
		"Sky",
		Route_Stock,
		"Sky",
		RouteScope::LandRoute,
	)
	.Route_Reason("upstream workbench {Name} shim in the Sky renderer (Tier{Name}={Value})"),

	Requirement::New(
		"Diagnostics",
		"StockTSNode",
		"Sky",
		Route_Stock,
		"Sky",
		RouteScope::LandRoute,
	)
	.Route_Reason("upstream workbench {Name} shim in the Sky renderer (Tier{Name}={Value})"),

	Requirement::New(
		"Clipboard",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"OpenExternal",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"DocumentMirror",
		"StockTSNode",
		"Sky",
		Route_Stock,
		"Sky",
		RouteScope::LandRoute,
	)
	.Route_Reason("upstream workbench {Name} shim in the Sky renderer (Tier{Name}={Value})"),

	Requirement::New(
		"ExtensionActivation",
		"StockTSNode",
		"Cocoon",
		Route_Stock,
		"Cocoon",
		RouteScope::LandRoute,
	)
	.Route_Reason("upstream extension-host {Name} shim in Cocoon (Tier{Name}={Value})"),

	Requirement::New(
		"ExtensionScan",
		"StockTSNode",
		"Cocoon",
		Route_Stock,
		"Cocoon",
		RouteScope::LandRoute,
	)
	.Route_Reason("upstream extension-host {Name} shim in Cocoon (Tier{Name}={Value})"),

	Requirement::New(
		"ModuleCache",
		"StockTSNode",
		"Cocoon",
		Route_Stock,
		"Cocoon",
		RouteScope::LandRoute,
	)
	.Route_Reason("upstream extension-host {Name} shim in Cocoon (Tier{Name}={Value})"),

	Requirement::New(
		"Telemetry",
		"StockTSNode",
		"Mist",
		Route_Stock,
		"Mist",
		RouteScope::LandRoute,
	)
	.Route_Reason("upstream telemetry shim with Mist diagnostics owner (TierTelemetry={Value})"),

	Requirement::New(
		"IPC",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"Terminal",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::Routed)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"SCM",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::Routed)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"Debug",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::Routed)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"LanguageFeatures",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::Routed)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"Search",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::Routed)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"OutputChannel",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::Routed)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"NativeHost",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::PinnedNative)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"TreeView",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::Routed)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"Storage",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::Routed)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"Model",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::Routed)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"Tasks",
		"ExternalService",
		"External",
		Route_Stock,
		"External",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::External)
	.Strict_Values(true)
	.Values(&[
		ValueRequirement::New("Mountain", "RustHost", "Mountain", Route_NativeGlue, "Mountain", "Land Mountain task host boundary (TierTasks={Value})"),

		ValueRequirement::New("Node", "ExternalService", "External", Route_Stock, "External", "stock external Tasks service in the Node/Cocoon extension host (TierTasks={Value})"),

		ValueRequirement::New("WebSocket", "StockTSNode", "Mountain", Route_Stock, "Mountain", "stock Tasks shim over the WebSocket tier with the Mountain owner (TierTasks={Value})"),
	])
	.Route_Reason("stock external Tasks service in the Node/Cocoon extension host (TierTasks={Value})"),

	Requirement::New(
		"Auth",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"Encryption",
		"RustHost",
		"Mountain",
		Route_NativeGlue,
		"Mountain",
		RouteScope::LandRoute,
	)
	.Tier_Gate(TierGate::Routed)
	.Route_Reason("Land Mountain {Name} host boundary (Tier{Name}={Value})"),

	Requirement::New(
		"WebSocket",
		"Disabled",
		"None",
		Route_Disabled,
		"None",
		RouteScope::EveryRoute,
	)
	.Strict_Values(true)
	.Values(&[
		ValueRequirement::New("Mountain", "RustHost", "Mountain", Route_NativeGlue, "Mountain", "Land Mountain WebSocket host boundary (TierWebSocket={Value})"),

		ValueRequirement::New("Mist", "RustHost", "Mist", Route_NativeGlue, "Mist", "Land Mist WebSocket transport tier (TierWebSocket={Value})"),
	])
	.Route_Reason("Land Mist WebSocket transport tier (TierWebSocket={Value})")
	.Disabled_Reason("Land Mist WebSocket tier disabled (route transport={Transport}); the stock upstream server WebSocket is the separate ServerWS capability"),

	Requirement::New(
		"ExtensionHost",
		"StockTSNode",
		"Cocoon",
		Route_NativeGlue,
		"Cocoon",
		RouteScope::EveryRoute,
	)
	.Strict_Values(true)
	.Values(&[
		ValueRequirement::New("Process", "StockTSNode", "Cocoon", Route_NativeGlue, "Cocoon", "Land Cocoon Process extension-host relay over the generated bridge (route ExtensionHost={ExtensionHost})"),

		ValueRequirement::New("ServerNode", "StockTSNode", "Upstream", Route_Stock, "Upstream", "stock upstream ServerNode extension host selected by route ExtensionHost={ExtensionHost}"),

		ValueRequirement::New("WebWorker", "StockTSNode", "Cocoon", Route_Stock, "Upstream", "stock upstream WebWorker extension host (extensionHostWorker.js in renderer/webview) selected by route ExtensionHost={ExtensionHost}; stock/automatic pending packaged browser probe"),

		ValueRequirement::New("GroveWASM", "StockTSNode", "Cocoon", Route_NativeGlue, "Grove", "GroveWASM extension host selected by route ExtensionHost={ExtensionHost}"),
	])
	.Route_Reason("Land Cocoon Process extension-host relay over the generated bridge (route ExtensionHost={ExtensionHost})")
	.Disabled_Reason("route ExtensionHost={ExtensionHost}: Land Cocoon Process relay not selected")
	.Disabled_Reason_Grove("GroveWASM extension host unavailable (Manifest ExtensionHostGrove unavailable; R6/R18 Disabled): extension->workbench, awaited results and extension-defined commands are Disabled; palette commands stay stock local workbench")
	.Disabled_Reason_None("route ExtensionHost=None: no extension host; extension->workbench, awaited results and extension-defined commands are N/A/Disabled; palette commands stay stock local workbench"),

	Requirement::New(
		"ServerNode",
		"StockTSNode",
		"Upstream",
		Route_Stock,
		"Upstream",
		RouteScope::EveryRoute,
	)
	.Strict_Values(true)
	.Values(&[
		ValueRequirement::New("ServerNode", "StockTSNode", "Upstream", Route_Stock, "Upstream", "stock upstream ServerNode extension host on route ExtensionHost={ExtensionHost}"),
	])
	.Route_Reason("stock upstream ServerNode extension host on route ExtensionHost={ExtensionHost}")
	.Disabled_Reason("route ExtensionHost={ExtensionHost}: stock upstream ServerNode extension host not selected; ExtensionHostWorker entry not selected here"),

	Requirement::New(
		"ServerWS",
		"StockTSNode",
		"Upstream",
		Route_Stock,
		"Upstream",
		RouteScope::EveryRoute,
	)
	.Strict_Values(true)
	.Values(&[
		ValueRequirement::New("ServerWS", "StockTSNode", "Upstream", Route_Stock, "Upstream", "stock upstream ServerWS transport on route transport={Transport}"),
	])
	.Route_Reason("stock upstream ServerWS transport on route transport={Transport}")
	.Disabled_Reason("route transport={Transport}: stock upstream ServerWS server transport not selected"),
];

/// Look up one capability's requirement row by canonical name.
pub fn Find(Name: &str) -> Option<&'static Requirement> {
	TABLE.iter().find(|Each| Each.Name == Name)
}

/// Whether one resolved tier value names the stock Node-server services
/// (`ServerNode`/`ServerWS`): any value requirement whose service host is
/// `StockTSNode` and service owner is `Upstream`.
pub fn Stock_Server_Value(Value: &str) -> bool {
	TABLE.iter().any(|Requirement| {
		Requirement.ValueRequirements.iter().any(|Each| {
			Each.Value == Value && Each.Host == "StockTSNode" && Each.Owner == "Upstream"
		})
	})
}

/// Validate the typed requirement table against the declared capability rows.
/// Every capability row must have exactly one requirement row with matching TierGate;
/// every requirement label must be in the closed vocabulary, value requirements must
/// name allowed values without duplicates, and strict rows must cover their allowed
/// non-Disabled values.
pub fn Problems(Capabilities: &[CapabilityRow]) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let Hosts: [&str; 4] = ["RustHost", "StockTSNode", "ExternalService", "Disabled"];

	let Routes: [&str; 3] = [Route_Stock, Route_NativeGlue, Route_Disabled];

	let mut Seen: BBTreeMap<&str, usize> = BBTreeMap::new();

	for Requirement in TABLE {
		*Seen.entry(Requirement.Name).or_insert(0) += 1;

		if !Capabilities.iter().any(|Each| Each.Name == Requirement.Name) {
			Out.push(format!(
				"capability-policy: requirement row `{}` has no declared capability row",
				Requirement.Name
			));
		}

		if !Hosts.contains(&Requirement.Host) {
			Out.push(format!(
				"capability-policy: capability `{}` has unknown Host `{}`",
				Requirement.Name, Requirement.Host
			));
		}

		if Requirement.Owner.trim().is_empty() {
			Out.push(format!(
				"capability-policy: capability `{}` has empty Owner",
				Requirement.Name
			));
		}

		if !Routes.contains(&Requirement.Route) {
			Out.push(format!(
				"capability-policy: capability `{}` has unknown Route `{}`",
				Requirement.Name, Requirement.Route
			));
		}

		if Requirement.RouteOwner.trim().is_empty() {
			Out.push(format!(
				"capability-policy: capability `{}` has empty RouteOwner",
				Requirement.Name
			));
		}

		if Requirement.RouteReason.trim().is_empty() {
			Out.push(format!(
				"capability-policy: capability `{}` has empty RouteReason",
				Requirement.Name
			));
		}

		let mut Values: BBTreeMap<&str, usize> = BBTreeMap::new();

		for Rule in Requirement.ValueRequirements {
			*Values.entry(Rule.Value).or_insert(0) += 1;

			if !Hosts.contains(&Rule.Host) {
				Out.push(format!(
					"capability-policy: capability `{}` value `{}` has unknown Host `{}`",
					Requirement.Name, Rule.Value, Rule.Host
				));
			}

			if Rule.Owner.trim().is_empty() {
				Out.push(format!(
					"capability-policy: capability `{}` value `{}` has empty Owner",
					Requirement.Name, Rule.Value
				));
			}

			if !Routes.contains(&Rule.Route) {
				Out.push(format!(
					"capability-policy: capability `{}` value `{}` has unknown Route `{}`",
					Requirement.Name, Rule.Value, Rule.Route
				));
			}

			if Rule.RouteOwner.trim().is_empty() {
				Out.push(format!(
					"capability-policy: capability `{}` value `{}` has empty RouteOwner",
					Requirement.Name, Rule.Value
				));
			}

			if Rule.Reason.trim().is_empty() {
				Out.push(format!(
					"capability-policy: capability `{}` value `{}` has empty Reason",
					Requirement.Name, Rule.Value
				));
			}
		}

		for (Value, Count) in &Values {
			if *Count > 1 {
				Out.push(format!(
					"capability-policy: capability `{}` has duplicate value requirement `{Value}`",
					Requirement.Name
				));
			}
		}

		if let Some(Row) = Capabilities.iter().find(|Each| Each.Name == Requirement.Name) {
			if Requirement.TierGate != Row.TierGate {
				Out.push(format!(
					"capability-policy: capability `{}` TierGate {} differs from declared TierGate {}",
					Requirement.Name,
					Requirement.TierGate.Key(),
					Row.TierGate.Key()
				));
			}

			for (Value, _) in &Values {
				if !Row.Values.iter().any(|Each| Each == Value) {
					Out.push(format!(
						"capability-policy: capability `{}` value requirement `{Value}` is not an allowed value",
						Requirement.Name
					));
				}
			}

			if Requirement.StrictValues {
				for Allowed in Row.Values {
					if *Allowed == "Disabled" {
						continue;
					}

					if !Values.contains_key(*Allowed) {
						Out.push(format!(
							"capability-policy: strict capability `{}` has no requirement for allowed value `{Allowed}`",
							Requirement.Name
						));
					}
				}
			}
		}
	}

	for (Name, Count) in &Seen {
		if *Count > 1 {
			Out.push(format!(
				"capability-policy: requirement table has duplicate row for `{Name}`"
			));
		}
	}

	for Row in Capabilities {
		if !Seen.contains_key(Row.Name) {
			Out.push(format!(
				"capability-policy: capability `{}` has no requirement row",
				Row.Name
			));
		}
	}

	Out
}

use bbtree::unsync::BBTreeMap;

use crate::Model::{CapabilityRow, TierGate};
