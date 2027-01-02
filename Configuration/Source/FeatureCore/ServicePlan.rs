//! # FeatureCore::ServicePlan: the derived Rust-eligible service plan
//!
//! ## Contract
//!
//! - `Rows(Core) -> Vec<Row>`: one row per FeatureCore capability, derived from
//!   the canonical registry rows (`Default`, `Domain`, `Strategy`, `Summary`),
//!   the typed `FeatureCore::CapabilityPolicy` requirement table (host, owner
//!   and TierGate slots), the tier default (`Tier<Name>` row in
//!   `Hosted::Environment::Registry`), the operation budget
//!   (`DecisionPolicy::Policy::Operation_Class_Decisions` keyed by domain) and
//!   the ownership crate spelling (`Ownership::Contract::Owner_Crate`). No
//!   service row is authored here and no second capability classification
//!   table exists.
//! - `Host_Of`/`Owner_Of`: classify each capability from its
//!   `CapabilityPolicy` requirement row, falling back to the generic
//!   value/strategy formula only for non-registry capabilities.
//! - `Host_For_Value`/`Owner_For_Value`: the same classification parameterized
//!   by an explicit tier value (used by `FeatureCore::ProfileSurfaces` to
//!   resolve the effective host/owner of a capability in every generated
//!   profile). Every classification delegates to the single
//!   `::FeatureCore::Service` owner over `CapabilityPolicy`; no second
//!   ownership table exists here.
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
//! - One row per `Core.Capabilities` entry: a capability removed from
//!   `FeatureCore::Registry::Capability::Capabilities::Fn` has no row here (for example the
//!   stock TypeScript/Node Tasks service keeps no Rust-host capability). A
//!   stale generated service-plan row is a projection freshness failure fixed
//!   by regeneration, never an authored row here.

/// Schema tag of the generated service-plan projections.
pub const Schema: &str = "land.service-plan/1";

pub use ::FeatureCore::Service::{
	Host_Disabled,
	Host_External,
	Host_Rust,
	Host_Stock,
};

/// Owner label for a stock upstream service: the Node server's forked upstream
/// extension host and upstream WebSocket upgrade, owned by the pinned VS Code
/// tree rather than a Land Element. The FeatureCore `Service` classification
/// (`::FeatureCore::Service::Owner_For_Value` / `Is_Stock_Owner`) must return
/// and accept this label for the same capabilities so the surface-capability
/// validator agrees with this projection.
pub const Owner_Stock_Upstream: &str = "Upstream";

/// Whether one capability names the stock Node-server service: `ServerNode`
/// (the upstream extension host forked by the Node server) or `ServerWS` (the
/// upstream WebSocket upgrade the server accepts). Derived from the typed
/// `CapabilityPolicy` table (host `StockTSNode`, owner `Upstream`); these are
/// distinct from the Land `ExtensionHost`/`WebSocket` capabilities (`WebSocket`
/// is the Land Mist transport, disabled unless `TierWebSocket=Mist`).
pub fn Stock_Server(Name: &str) -> bool {
	CapabilityPolicy::Find(Name).map_or(false, |Requirement| {
		Requirement.Host == Host_Stock && Requirement.Owner == Owner_Stock_Upstream
	})
}

/// One derived service-plan row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
	pub Service: String,

	pub Domain: String,

	pub TierDefault: String,

	pub Host: &'static str,

	pub Owner: &'static str,

	pub OwnerCrate: String,

	pub OperationClass: &'static str,

	pub TimeoutMilliseconds: u64,

	pub RetryMilliseconds: u64,

	pub Strategy: &'static str,

	pub TierGate: String,

	pub Guard: String,

	pub Rationale: String,

	pub FollowUp: String,
}

/// Classify one capability from one tier value and its strategy; any value
/// declared by a capability row comes from the typed `CapabilityPolicy` table
/// through `Service::Host_Of`.
pub fn Host_For_Value(Value: &str, Strategy: Strategy) -> &'static str {
	Service::Host_Of(Value, Strategy)
}

/// Classify one capability from its requirement row host slot, falling back to
/// the value/strategy classification for non-registry capabilities.
pub fn Host_Of(Capability: &CapabilityDef) -> &'static str {
	CapabilityPolicy::Find(&Capability.Name)
		.map(|Requirement| Requirement.Host)
		.unwrap_or_else(|| Host_For_Value(&Capability.Default, Capability.Strategy))
}

/// The owner Element for one capability from its domain, tier value and host;
/// stock-server values come from the typed `CapabilityPolicy` value rules.
pub fn Owner_For_Value(Domain: &str, Value: &str, Host: &str) -> &'static str {
	if CapabilityPolicy::Stock_Server_Value(Value) {
		return Owner_Stock_Upstream;
	}

	Service::Owner_For_Value(Domain, Value, Host)
}

/// The owner Element for one capability from its requirement row owner slot,
/// falling back to the generic domain/default/strategy classification for
/// non-registry capabilities.
pub fn Owner_Of(Capability: &CapabilityDef, _Host: &str) -> &'static str {
	if let Some(Requirement) = CapabilityPolicy::Find(&Capability.Name) {
		return Requirement.Owner;
	}

	Service::Owner_Of(
		&Capability.Domain,
		&Capability.Default,
		Capability.Strategy,
	)
}

/// The operation-budget class that governs one capability domain.
pub fn Operation_Class_Of(Domain: &str) -> &'static str {
	Service::Operation_Class_Of(Domain)
}

fn Operation_Budget(Class: &str) -> (u64, u64) {
	for Row in ::DecisionPolicy::Policy::Operation_Class_Decisions() {
		if Row.Key != Class {
			continue;
		}

		let mut Timeout: u64 = 0;

		let mut Retry: u64 = 0;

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

fn Tier_Default(Capability: &CapabilityDef) -> String {
	Service::Tier_Default(&Capability.Name, &Capability.Default)
}

fn Follow_Up(Capability: &CapabilityDef, Host: &str) -> String {
	match Host {
		Host_Rust => {
			format!(
				"Rust-eligible: close and verify the Rust host owner for {} ({})",
				Capability.Name,
				Capability.Strategy.Key()
			)
		},

		Host_Stock => format!("Stock TS/Node owner: {}", Capability.Summary),

		Host_External => format!("External service: {}", Capability.Summary),

		_ => String::from("None: disabled capability"),
	}
}

/// Derive one row per FeatureCore capability.
pub fn Rows(Core: &Core) -> Vec<Row> {
	let mut Out: Vec<Row> = Vec::new();

	for Capability in &Core.Capabilities {
		let Host = Host_Of(Capability);

		let Owner = Owner_Of(Capability, Host);

		let Stock_Server_Row = Stock_Server(&Capability.Name);

		let TierGate = CapabilityPolicy::Find(&Capability.Name)
			.map(|Requirement| Requirement.TierGate)
			.unwrap_or(Capability.TierGate);

		let OwnerCrate = if Owner == "None"
			|| Owner == "External"
			|| Owner == Owner_Stock_Upstream
		{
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
			Service: Capability.Name.clone(),

			Domain: Capability.Domain.clone(),

			TierDefault,

			Host,

			Owner,

			OwnerCrate,

			OperationClass,

			TimeoutMilliseconds,

			RetryMilliseconds,

			Strategy: Capability.Strategy.Key(),

			TierGate: TierGate.Key().to_string(),

			Guard: format!(
				"OwnerGate:{Host};Tier:{}",
				TierGate.Key()
			),

			Rationale,

			FollowUp: match Stock_Server_Row {
				true => {
					format!("Stock upstream owner: {}", Capability.Summary)
				},

				false => Follow_Up(Capability, Host),
			},
		});
	}

	Out
}

fn Quoted(Text: &str) -> String {
	format!("\"{}\"", Hosted::Escape::Rust::Fn(Text))
}

/// Render the typed Rust projection consumed by Mountain.
pub fn Render_Rust(Core: &Core) -> String {
	let mut Out = String::from(
		"//! # Mountain::Generated::FeatureCore::ServicePlan: generated Rust-eligible service plan\n\
//!\n\
//! ## Contract\n\
//!\n\
//! - `ServicePlanRow`: one service capability row with `Service`, `Domain`,\n\
//!   `TierDefault`, `Host`, `Owner`, `OwnerCrate`, `OperationClass`,\n\
//!   `TimeoutMilliseconds`, `RetryMilliseconds`, `Strategy`, `TierGate`, `Guard`,\n\
//!   `Rationale` and `FollowUp`.\n\
//! - `SERVICE_PLAN` holds every generated row in registry order; `Rows()` returns\n\
//!   the table, `Find(Service)` looks one row up by service id and\n\
//!   `Rust_Eligible()` filters rows whose `Host` is `HOST_RUST`.\n\
//!\n\
//! ## Limits\n\
//!\n\
//! - Data and thin lookup helpers only; Mountain owns service-plan policy over\n\
//!   the rows.\n\
//! - Generated; edit the Maintain FeatureCore registry, tier defaults, owner\n\
//!   contract or decision policy and regenerate, never this file.\n\
// Generated by Maintain FeatureCore; do not edit.\n\
// Source: Element/Maintain/FeatureCore/Source/Registry.rs (capabilities) + Hosted::Environment::Registry (tier defaults) + Ownership::Contract (owner crate) + DecisionPolicy::Policy (operation budgets)\n\
// Schema: land.service-plan/1\n\n",
	);

	let _ = writeln!(Out, "pub const SCHEMA:&str = {};\n", Quoted(Schema));

	let _ =
		writeln!(Out, "pub const HOST_RUST:&str = {};\n", Quoted(Host_Rust));

	let _ =
		writeln!(Out, "pub const HOST_STOCK:&str = {};\n", Quoted(Host_Stock));

	let _ = writeln!(
		Out,
		"pub const HOST_EXTERNAL:&str = {};\n",
		Quoted(Host_External)
	);

	let _ = writeln!(
		Out,
		"pub const HOST_DISABLED:&str = {};\n",
		Quoted(Host_Disabled)
	);

	Out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub struct ServicePlanRow {\n\tpub Service:&'static str,\n\n\tpub Domain:&'static str,\n\n\tpub TierDefault:&'static str,\n\n\tpub Host:&'static str,\n\n\tpub Owner:&'static str,\n\n\tpub OwnerCrate:&'static str,\n\n\tpub OperationClass:&'static str,\n\n\tpub TimeoutMilliseconds:u64,\n\n\tpub RetryMilliseconds:u64,\n\n\tpub Strategy:&'static str,\n\n\tpub TierGate:&'static str,\n\n\tpub Guard:&'static str,\n\n\tpub Rationale:&'static str,\n\n\tpub FollowUp:&'static str,\n}\n\n");

	Out.push_str("pub const SERVICE_PLAN:&[ServicePlanRow] = &[\n");

	for Row in Rows(Core) {
		let _ = writeln!(
			Out,
			"\tServicePlanRow {{ Service:{}, Domain:{}, TierDefault:{}, Host:{}, Owner:{}, OwnerCrate:{}, OperationClass:{}, TimeoutMilliseconds:{}, RetryMilliseconds:{}, Strategy:{}, TierGate:{}, Guard:{}, Rationale:{}, FollowUp:{} }},",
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
			Quoted(&Row.TierGate),
			Quoted(&Row.Guard),
			Quoted(&Row.Rationale),
			Quoted(&Row.FollowUp)
		);
	}

	Out.push_str("];\n\npub fn Rows() -> &'static [ServicePlanRow] {\n\tSERVICE_PLAN\n}\n\npub fn Find(Service:&str) -> Option<&'static ServicePlanRow> {\n\tSERVICE_PLAN.iter().find(|Row| Row.Service == Service)\n}\n\npub fn Rust_Eligible() -> impl Iterator<Item = &'static ServicePlanRow> {\n\tSERVICE_PLAN.iter().filter(|Row| Row.Host == HOST_RUST)\n}\n");

	Out
}

/// JSDoc module header emitted before the rendered TypeScript body.
const TypeScript_Header: &str = r#"/**
 * # Common/TypeScript/Generated/FeatureCore/ServicePlan.ts: generated service host, ownership and tier plan rows.
 *
 * @module Generated/FeatureCore/ServicePlan
 *
 * ## Contract
 *
 * - `ServiceHost` is the closed host union (`RustHost`, `StockTSNode`, `ExternalService`, `Disabled`); `ServicePlanRow` types one service row and `SERVICE_PLAN` lists every generated row in registry order.
 * - `FindService` returns the row for a service id or `undefined`; `RustEligibleServices` filters the rows whose `Host` is `RustHost`.
 * - Generated by `Maintain FeatureCore` from the canonical FeatureCore registry, tier defaults, owner contract and `Maintain.DecisionPolicy` operation budgets; never edit by hand.
 *
 * ## Limits
 *
 * - Data and thin lookup helpers only; Mountain owns service-plan policy over the rows.
 * - Budgets and owner fields are copied at generation time; runtime timeout overrides and host availability are not read here.
 */

"#;

/// Render the typed TypeScript projection consumed by Common consumers.
pub fn Render_TS(Core: &Core) -> String {
	let mut Out = String::from(
		"// Generated by Maintain FeatureCore; do not edit.\n// Schema: land.service-plan/1\n",
	);

	Out.push_str(TypeScript_Header);

	Out.push_str("export type ServiceHost = \"RustHost\" | \"StockTSNode\" | \"ExternalService\" | \"Disabled\";\n\nexport interface ServicePlanRow {\n\treadonly Service: string;\n\treadonly Domain: string;\n\treadonly TierDefault: string;\n\treadonly Host: ServiceHost;\n\treadonly Owner: string;\n\treadonly OwnerCrate: string;\n\treadonly OperationClass: string;\n\treadonly TimeoutMilliseconds: number;\n\treadonly RetryMilliseconds: number;\n\treadonly Strategy: string;\n\treadonly TierGate: string;\n\treadonly Guard: string;\n\treadonly Rationale: string;\n\treadonly FollowUp: string;\n}\n\n");

	Out.push_str("export const SERVICE_PLAN: readonly ServicePlanRow[] = [\n");

	for Row in Rows(Core) {
		let _ = writeln!(
			Out,
			"\t{{ Service: {}, Domain: {}, TierDefault: {}, Host: {}, Owner: {}, OwnerCrate: {}, OperationClass: {}, TimeoutMilliseconds: {}, RetryMilliseconds: {}, Strategy: {}, TierGate: {}, Guard: {}, Rationale: {}, FollowUp: {} }},",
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
			Quoted(&Row.TierGate),
			Quoted(&Row.Guard),
			Quoted(&Row.Rationale),
			Quoted(&Row.FollowUp)
		);
	}

	Out.push_str("];\n\nexport const FindService = (Service: string): ServicePlanRow | undefined => SERVICE_PLAN.find((Row) => Row.Service === Service);\n\nexport const RustEligibleServices = (): readonly ServicePlanRow[] => SERVICE_PLAN.filter((Row) => Row.Host === \"RustHost\");\n");

	Out
}

use std::fmt::Write as _;

use ::FeatureCore::{
	CapabilityPolicy,
	Model::{CapabilityDef, Core, Strategy},
	Service,
};
