//! # FeatureCore::Service: the derived capability ownership classification
//!
//! ## Contract
//!
//! - `Host_Of`, `Owner_For_Value`, `Owner_Of`, `Operation_Class_Of`,
//!   `Tier_Default`, `Surface_Kind_Of`, `Pattern_Of` and `Implementation_Of`
//!   are the one derived classification of every FeatureCore capability from
//!   its declared registry row (`Domain`, `Default`, `Strategy`, `Name`) and
//!   the `Hosted::Environment::Registry` tier default.
//!   `Maintain::FeatureCore::ServicePlan` and
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor` both consume this
//!   module; no second ownership table exists.
//! - `Owner_Of` names the Rust host owner for a `RustNativeHostBoundary`
//!   transport tier (`Mountain` for the Mountain channel boundary, `Vine` for
//!   gRPC, `Mist` for the WebSocket tier); a stock upstream TypeScript shim
//!   (`Wind`, `Sky`, `Cocoon`) is never the Rust host owner of a native host
//!   boundary. The renderer-side shim stays named by the capability row's
//!   implementation text and by the per-wire SurfaceDescriptor rows.
//! - `Is_Rust_Owner` / `Is_Stock_Owner` classify an owner for the
//!   `surface-descriptor` validator: a `RustHost` capability must name a Rust
//!   owner and a `StockTSNode` / `ExternalService` capability must name a
//!   stock/external owner.
//!
//! ## Limits
//!
//! - Pure classification only; no file reads, no writes and no budget lookup.
//!   Operation timeouts/retries remain in `DecisionPolicy`.

/// Host label: the capability's Rust host owner (`Mountain`/`Mist`/`Vine`).
pub const Host_Rust: &str = "RustHost";

/// Host label: the stock VS Code TypeScript/Node owner.
pub const Host_Stock: &str = "StockTSNode";

/// Host label: an external service or built-in provider outside the host
/// boundary.
pub const Host_External: &str = "ExternalService";

/// Host label: the capability is disabled.
pub const Host_Disabled: &str = "Disabled";

/// Owner label: no owner (disabled capability).
pub const Owner_None: &str = "None";

/// Owner label: an external service or built-in provider.
pub const Owner_External: &str = "External";

/// Owner label: the stock upstream VS Code host/transport owner (stock server
/// extension host and server WebSocket; no Land Rust owner is involved).
pub const Owner_Upstream: &str = "Upstream";

/// Parse the stable kebab-case strategy key used in generated tables.
pub fn Strategy_Parse(Key: &str) -> Option<Strategy> {

	match Key {
		"upstream-typescript-shim" => Some(Strategy::UpstreamTypeScriptShim),

		"rust-native-host-boundary" => Some(Strategy::RustNativeHostBoundary),

		"rust-native-performance" => Some(Strategy::RustNativePerformance),

		"cocoon" => Some(Strategy::Cocoon),

		"extension" => Some(Strategy::Extension),

		"tauri-command" => Some(Strategy::TauriCommand),

		"os" => Some(Strategy::OS),

		_ => None,
	}
}

/// Classify one capability from its tier default and strategy.
pub fn Host_Of(Default: &str, Strategy: Strategy) -> &'static str {

	match Default {
		"Disabled" => Host_Disabled,

		"Mountain" | "Mist" | "gRPC" => Host_Rust,

		"Process" => Host_Stock,

		"ServerNode" | "ServerWS" | "WebWorker" | "GroveWASM" => {
			Host_Stock
		},

		"Node" => {
			if Strategy.Is_Native() {
				Host_Rust
			} else {
				Host_External
			}
		},

		_ => {
			if Strategy.Is_Native() {
				Host_Rust
			} else {
				Host_Stock
			}
		},
	}
}

/// The owner Element for one capability from its domain, one tier value and
/// the classified host. Transport capabilities with a Rust host classification
/// name the Rust host Element (`Mountain` for the Mountain channel boundary,
/// `Vine` for gRPC, `Mist` for the Mist/WebSocket tier); the stock upstream
/// server transport and extension host name `Upstream`, and other stock shims
/// name their Element owner (`Wind`, `Sky`, `Cocoon`).
pub fn Owner_For_Value(Domain: &str, Value: &str, Host: &str) -> &'static str {

	if Host == Host_Disabled {
		return Owner_None;
	}

	if Host == Host_External {
		return Owner_External;
	}

	match Domain {
		"Host" => "Mountain",

		"Workbench" => {
			if Host == Host_Rust {
				"Mountain"
			} else {
				"Sky"
			}
		},

		// Stock ServerNode is the upstream VS Code server extension host and
		// names the upstream owner; the Land Cocoon Process relay, WebWorker
		// host and GroveWASM host keep the extension-host Element owner.
		"ExtensionHost" => {
			match Value {
				"ServerNode" => Owner_Upstream,

				_ => "Cocoon",
			}
		},

		"Transport" => {
			match Value {
				"Mist" => "Mist",

				"gRPC" => "Vine",

				"Mountain" => "Mountain",

				"ServerWS" => Owner_Upstream,

				"Disabled" => Owner_None,

				_ => {
					if Host == Host_Rust {
						"Mountain"
					} else {
						"Wind"
					}
				},
			}
		},

		"Diagnostics" => "Mist",

		_ => "Mountain",
	}
}

/// The owner Element for one capability, derived from domain, tier default and
/// strategy.
pub fn Owner_Of(
	Domain: &str,

	Default: &str,

	Strategy: Strategy,
) -> &'static str {

	Owner_For_Value(Domain, Default, Host_Of(Default, Strategy))
}

/// The operation-budget class that governs one capability domain.
pub fn Operation_Class_Of(Domain: &str) -> &'static str {

	match Domain {
		"Transport" => "Relay.Request",

		"ExtensionHost" => "Relay.Activation",

		"Diagnostics" => "Telemetry.RetryBase",

		_ => "Rpc.Request",
	}
}

/// The tier default of one capability: the `Tier<Name>` row of
/// `Hosted::Environment::Registry`, falling back to the capability's declared
/// default when the environment registry has no row.
pub fn Tier_Default(Name: &str, Fallback: &str) -> String {

	let Key = format!("Tier{Name}");

	Hosted::Environment::Registry::Find(&Key)
		.map(|Row| Row.Default.to_string())
		.filter(|Value| !Value.is_empty())
		.unwrap_or_else(|| Fallback.to_string())
}

/// The closed SurfaceKind of one capability contract, derived from its domain,
/// tier default, strategy and name. Transport gRPC/shared-memory capabilities
/// are `ExternalProtocol`; other transport capabilities are the
/// `HostBoundaryIPC` channel boundary; durable storage is `State`; the
/// extension host is `MainThreadProtocol`; the remaining host/workbench
/// capabilities are `WorkbenchService`.
pub fn Surface_Kind_Of(
	Name: &str,

	Domain: &str,

	Default: &str,

	Strategy: Strategy,
) -> Kind::Enum {

	let Host = Host_Of(Default, Strategy);

	if Host == Host_Disabled {
		return Kind::Enum::WorkbenchService;
	}

	match Domain {
		"Transport" => {
			match Default {
				"gRPC" | "SharedMemory" => Kind::Enum::ExternalProtocol,

				_ => Kind::Enum::HostBoundaryIPC,
			}
		},

		"Host" => {
			if Name == "Storage" {
				Kind::Enum::State
			} else {
				Kind::Enum::WorkbenchService
			}
		},

		"ExtensionHost" => Kind::Enum::MainThreadProtocol,

		_ => Kind::Enum::WorkbenchService,
	}
}

/// The closed Pattern of one capability contract, derived from its kind and
/// domain.
pub fn Pattern_Of(
	Name: &str,

	Domain: &str,

	Default: &str,

	Strategy: Strategy,
) -> Pattern::Enum {

	match Surface_Kind_Of(Name, Domain, Default, Strategy) {
		Kind::Enum::ExternalProtocol | Kind::Enum::MainThreadProtocol => {
			Pattern::Enum::RequestResponse
		},

		Kind::Enum::State => Pattern::Enum::StateSnapshot,

		Kind::Enum::HostBoundaryIPC => Pattern::Enum::Command,

		_ => {
			if Domain == "Diagnostics" {
				Pattern::Enum::Notification
			} else {
				Pattern::Enum::Command
			}
		},
	}
}

/// The implementation kind of one capability contract, derived from its host
/// classification and strategy.
pub fn Implementation_Of(
	Default: &str,

	Strategy: Strategy,
) -> State::Implementation::Enum {

	let Host = Host_Of(Default, Strategy);

	match Host {
		Host_Disabled => State::Implementation::Enum::Disabled,

		Host_External => State::Implementation::Enum::Stock,

		Host_Stock => State::Implementation::Enum::Stock,

		_ => {
			if Strategy.Is_Native() {
				State::Implementation::Enum::Native
			} else {
				State::Implementation::Enum::Bridge
			}
		},
	}
}

/// Whether an owner label names a Rust host Element.
pub fn Is_Rust_Owner(Owner: &str) -> bool {

	matches!(
		Owner,

		"Mountain"
			| "Vine"
			| "Mist"
			| "Air"
			| "Rest"
			| "Common"
			| "Maintain"
			| "Echo"
			| "Grove"
			| "Exchange"
			| "Cache"
	)
}

/// Whether an owner label names a stock TypeScript/Node shim or an external
/// service.
pub fn Is_Stock_Owner(Owner: &str) -> bool {

	matches!(Owner, "Wind" | "Sky" | "Cocoon" | "External" | "Upstream" | "None")
}

use Common::Surface::{Kind, Pattern, State};

use crate::Model::Strategy;
