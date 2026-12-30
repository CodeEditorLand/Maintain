//! # FeatureCore::ServicePlan: the derived Rust-eligible service plan
//!
//! ## Contract
//!
//! - `Rows(Core) -> Vec<Row>`: one row per FeatureCore capability, derived from
//!   the canonical registry rows (`Default`, `Domain`, `Strategy`, `Summary`),
//!   the tier default (`Tier<Name>` row in `Hosted::Environment::Registry`), the
//!   operation budget (`DecisionPolicy::Policy::Operation_Class_Decisions` keyed
//!   by domain) and the ownership crate spelling
//!   (`Ownership::Contract::Owner_Crate`). No service row is authored here.
//! - `Host_Of`: classifies each capability as `RustHost`, `StockTSNode`,
//!   `ExternalService` or `Disabled` from its tier default and strategy.
//! - `Host_For_Value`/`Owner_For_Value`: the same classification parameterized
//!   by an explicit tier value (used by `FeatureCore::ProfileSurfaces` to
//!   resolve the effective host/owner of a capability in every generated
//!   profile); `Host_Of`/`Owner_Of` delegate to them for the registry default.
//! - `Render_Rust(Core)` emits `Contract::ServicePlanModule` and
//!   `Render_TS(Core)` emits `Contract::ServicePlanTypeScriptModule`; both are
//!   deterministic typed projections of the same rows.
//! - `FollowUp` names the follow-up obligation for every Rust-eligible row
//!   (Rust host owner); non-Rust rows carry their stock/external owner note.
//!
//! ## Limits
//!
//! - Capability-level plan only: RPC method ownership stays with the generated
//!   `MainThreadProtocol.ts`; feature-level rows stay in `FeatureCore` itself.
//! - Pure text; writes nothing (the derivation engine writes artifacts).

use ::FeatureCore::Model::{CapabilityDef, Core, Strategy};

use ::FeatureCore::Service;

/// Schema tag of the generated service-plan projections.
pub const Schema:&str = "land.service-plan/1";

pub use ::FeatureCore::Service::{Host_Disabled, Host_External, Host_Rust, Host_Stock};

/// One derived service-plan row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
	pub Service:String,

	pub Domain:String,

	pub TierDefault:String,

	pub Host:&'static str,

	pub Owner:&'static str,

	pub OwnerCrate:String,

	pub OperationClass:&'static str,

	pub TimeoutMilliseconds:u64,

	pub RetryMilliseconds:u64,

	pub Strategy:&'static str,

	pub Rationale:String,

	pub FollowUp:String,
}

/// Classify one capability from one tier value and its strategy.
pub fn Host_For_Value(Value:&str, Strategy:Strategy) -> &'static str {
	match Value {
		"Disabled" => Host_Disabled,

		"Mountain" | "Mist" | "gRPC" => Host_Rust,

		"Process" => Host_Stock,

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

/// Classify one capability from its tier default and strategy.
pub fn Host_Of(Capability:&CapabilityDef) -> &'static str {
	Host_For_Value(&Capability.Default, Capability.Strategy)
}

/// The owner Element for one capability from its domain, tier value and host.
pub fn Owner_For_Value(Domain:&str, Value:&str, Host:&str) -> &'static str {
	if Host == Host_Disabled {
		return "None";
	}

	if Host == Host_External {
		return "External";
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

		"ExtensionHost" => "Cocoon",

 		"Transport" => match Value {
			"Mist" => "Mist",

			"gRPC" => "Vine",

			"Disabled" => "None",

			_ => "Wind",
		},

		"Diagnostics" => "Mist",

		_ => "Mountain",
	}
}

/// The owner Element for one capability, derived from host and domain.
pub fn Owner_Of(Capability:&CapabilityDef, Host:&str) -> &'static str {
	Owner_For_Value(&Capability.Domain, &Capability.Default, Host)
}

/// The operation-budget class that governs one capability domain.
pub fn Operation_Class_Of(Domain:&str) -> &'static str {
	match Domain {
		"Transport" => "Relay.Request",

		"ExtensionHost" => "Relay.Activation",

		"Diagnostics" => "Telemetry.RetryBase",

		_ => "Rpc.Request",
	}
}

fn Operation_Budget(Class:&str) -> (u64, u64) {
	for Row in ::DecisionPolicy::Policy::Operation_Class_Decisions() {
		if Row.Key != Class {
			continue;
		}

		let mut Timeout:u64 = 0;

		let mut Retry:u64 = 0;

		for Part in Row.Value.split(';') {
			if let Some(Text) = Part.strip_prefix("TimeoutMs=") {
				Timeout = Text.parse().unwrap_or(0);
			}

			if let Some(Text) = Part.strip_prefix("RetryMs=") {
				Retry = Text.parse().unwrap_or(0);
			}
		}

		return (Timeout, Retry);
	}

	(0, 0)
}

fn Tier_Default(Capability:&CapabilityDef) -> String {
	let Key = format!("Tier{}", Capability.Name);

	Hosted::Environment::Registry::Find(&Key)
		.map(|Row| Row.Default.to_string())
		.filter(|Value| !Value.is_empty())
		.unwrap_or_else(|| Capability.Default.clone())
}

fn Follow_Up(Capability:&CapabilityDef, Host:&str) -> String {
	match Host {
		Host_Rust => format!(
			"Rust-eligible: close and verify the Rust host owner for {} ({})",
			Capability.Name,
			Capability.Strategy.Key()
		),

		Host_Stock => format!("Stock TS/Node owner: {}", Capability.Summary),

		Host_External => format!("External service: {}", Capability.Summary),

		_ => String::from("None: disabled capability"),
	}
}

/// Derive one row per FeatureCore capability.
pub fn Rows(Core:&Core) -> Vec<Row> {
	let mut Out:Vec<Row> = Vec::new();

	for Capability in &Core.Capabilities {
		let Host = Host_Of(Capability);

		let Owner = Owner_Of(Capability, Host);

		let OwnerCrate = if Owner == "None" || Owner == "External" {
			String::new()
		} else {
			crate::Ownership::Contract::Owner_Crate(Owner)
		};

		let TierDefault = Tier_Default(Capability);

		let OperationClass = Operation_Class_Of(&Capability.Domain);

		let (TimeoutMilliseconds, RetryMilliseconds) =
			Operation_Budget(OperationClass);

		let Rationale = format!(
			"{}; tier default {}; {} strategy",
			Capability.Summary,
			TierDefault,
			Capability.Strategy.Key()
		);

		Out.push(Row {
			Service:Capability.Name.clone(),

			Domain:Capability.Domain.clone(),

			TierDefault,

			Host,

			Owner,

			OwnerCrate,

			OperationClass,

			TimeoutMilliseconds,

			RetryMilliseconds,

			Strategy:Capability.Strategy.Key(),

			Rationale,

			FollowUp:Follow_Up(Capability, Host),
		});
	}

	Out
}

fn Quoted(Text:&str) -> String {
	format!("\"{}\"", Hosted::Escape::Rust::Fn(Text))
}

/// Render the typed Rust projection consumed by Mountain.
pub fn Render_Rust(Core:&Core) -> String {
	let mut Out = String::from(
		"// Generated by Maintain FeatureCore; do not edit.\n// Source: Element/Maintain/FeatureCore/Source/Registry.rs (capabilities) + Hosted::Environment::Registry (tier defaults) + Ownership::Contract (owner crate) + DecisionPolicy::Policy (operation budgets)\n// Schema: land.service-plan/1\n\n",
	);

	let _ = writeln!(Out, "pub const SCHEMA:&str = {};\n", Quoted(Schema));

	let _ = writeln!(Out, "pub const HOST_RUST:&str = {};\n", Quoted(Host_Rust));

	let _ = writeln!(Out, "pub const HOST_STOCK:&str = {};\n", Quoted(Host_Stock));

	let _ = writeln!(Out, "pub const HOST_EXTERNAL:&str = {};\n", Quoted(Host_External));

	let _ = writeln!(Out, "pub const HOST_DISABLED:&str = {};\n", Quoted(Host_Disabled));

	Out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub struct ServicePlanRow {\n\tpub Service:&'static str,\n\n\tpub Domain:&'static str,\n\n\tpub TierDefault:&'static str,\n\n\tpub Host:&'static str,\n\n\tpub Owner:&'static str,\n\n\tpub OwnerCrate:&'static str,\n\n\tpub OperationClass:&'static str,\n\n\tpub TimeoutMilliseconds:u64,\n\n\tpub RetryMilliseconds:u64,\n\n\tpub Strategy:&'static str,\n\n\tpub Rationale:&'static str,\n\n\tpub FollowUp:&'static str,\n}\n\n");

	Out.push_str("pub const SERVICE_PLAN:&[ServicePlanRow] = &[\n");

	for Row in Rows(Core) {
		let _ = writeln!(
			Out,
			"\tServicePlanRow {{ Service:{}, Domain:{}, TierDefault:{}, Host:{}, Owner:{}, OwnerCrate:{}, OperationClass:{}, TimeoutMilliseconds:{}, RetryMilliseconds:{}, Strategy:{}, Rationale:{}, FollowUp:{} }},",
			Quoted(&Row.Service),
			Quoted(&Row.Domain),
			Quoted(&Row.TierDefault),
			Quoted(Row.Host),
			Quoted(Row.Owner),
			Quoted(&Row.OwnerCrate),
			Quoted(Row.OperationClass),
			Row.TimeoutMilliseconds,
			Row.RetryMilliseconds,
			Quoted(Row.Strategy),
			Quoted(&Row.Rationale),
			Quoted(&Row.FollowUp)
		);
	}

	Out.push_str("];\n\npub fn Rows() -> &'static [ServicePlanRow] {\n\tSERVICE_PLAN\n}\n\npub fn Find(Service:&str) -> Option<&'static ServicePlanRow> {\n\tSERVICE_PLAN.iter().find(|Row| Row.Service == Service)\n}\n\npub fn Rust_Eligible() -> impl Iterator<Item = &'static ServicePlanRow> {\n\tSERVICE_PLAN.iter().filter(|Row| Row.Host == HOST_RUST)\n}\n");

	Out
}

/// Render the typed TypeScript projection consumed by Common consumers.
pub fn Render_TS(Core:&Core) -> String {
	let mut Out = String::from(
		"// Generated by Maintain FeatureCore; do not edit.\n// Schema: land.service-plan/1\n\n",
	);

	Out.push_str("export type ServiceHost = \"RustHost\" | \"StockTSNode\" | \"ExternalService\" | \"Disabled\";\n\nexport interface ServicePlanRow {\n\treadonly Service: string;\n\treadonly Domain: string;\n\treadonly TierDefault: string;\n\treadonly Host: ServiceHost;\n\treadonly Owner: string;\n\treadonly OwnerCrate: string;\n\treadonly OperationClass: string;\n\treadonly TimeoutMilliseconds: number;\n\treadonly RetryMilliseconds: number;\n\treadonly Strategy: string;\n\treadonly Rationale: string;\n\treadonly FollowUp: string;\n}\n\n");

	Out.push_str("export const SERVICE_PLAN: readonly ServicePlanRow[] = [\n");

	for Row in Rows(Core) {
		let _ = writeln!(
			Out,
			"\t{{ Service: {}, Domain: {}, TierDefault: {}, Host: {}, Owner: {}, OwnerCrate: {}, OperationClass: {}, TimeoutMilliseconds: {}, RetryMilliseconds: {}, Strategy: {}, Rationale: {}, FollowUp: {} }},",
			Quoted(&Row.Service),
			Quoted(&Row.Domain),
			Quoted(&Row.TierDefault),
			Quoted(Row.Host),
			Quoted(Row.Owner),
			Quoted(&Row.OwnerCrate),
			Quoted(Row.OperationClass),
			Row.TimeoutMilliseconds,
			Row.RetryMilliseconds,
			Quoted(Row.Strategy),
			Quoted(&Row.Rationale),
			Quoted(&Row.FollowUp)
		);
	}

	Out.push_str("];\n\nexport const FindService = (Service: string): ServicePlanRow | undefined => SERVICE_PLAN.find((Row) => Row.Service === Service);\n\nexport const RustEligibleServices = (): readonly ServicePlanRow[] => SERVICE_PLAN.filter((Row) => Row.Host === \"RustHost\");\n");

	Out
}

use std::fmt::Write as _;
