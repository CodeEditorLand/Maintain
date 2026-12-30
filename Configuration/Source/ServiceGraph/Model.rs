//! # ServiceGraph::Model: plain data rows shared by the graph and report
//!
//! ## Contract
//!
//! - `Service`, `Resolution`, `Consumer`: deserialize the generated Rest
//!   `services.json` / `consumers.json` rows with their PascalCase field names.
//! - `Registration`, `Unresolved`, `Dynamic`, `Call`, `CollectionCall`,
//!   `ImportBinding`: workbench DI facts extracted from the AST.
//! - `UnusedRegistration`, `UnusedService`, `DynamicOnlyService`,
//!   `DuplicateModule`, `Duplicate`, `MultiRegistrant`: analysis rows.
//! - `Exposed`, `TauriProvider`, `MissingProvider`, `Finding`: report rows.
//!
//! ## Limits
//!
//! - Plain data only; behaviour lives in the analysis modules.

/// How the container resolves a service: the derivation behind the key.
///
/// Reuses the Store contract's typed owner instead of duplicating its fields.
pub type Resolution = Store::Contract::Service::Resolution;

/// One declared VS Code service from `services.json`.
///
/// Reuses the Store contract's typed owner (`Store::Contract::Service::Type`),
/// the same row type the Services codegen reads through
/// `Build::Contract::Fact::Read`, so validation/defaults/key logic stays one
/// definition.
pub type Service = Store::Contract::Service::Type;

/// One consumer edge from `consumers.json`.
///
/// Reuses the Store projection's typed owner
/// (`Store::Projection::Consumer::Type`), the same row type Rest's fact scan
/// and the canonical fact reader produce.
pub type Consumer = Store::Projection::Consumer::Type;

/// One named import binding: local name -> imported name and source module.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ImportBinding {
	pub imported:String,

	pub from:String,
}

/// One `registerSingleton` call extracted from a workbench module.
#[derive(
	Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Call {
	pub symbol:String,

	pub implementation:String,

	pub mode:String,
}

/// One `serviceCollection.set` / `registerInstance` call.
#[derive(
	Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct CollectionCall {
	pub symbol:String,

	pub implementation:String,
}

/// One statically resolved registration.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Registration {
	pub kind:String,

	pub service:String,

	pub symbol:String,

	pub module:String,

	pub side:String,

	pub registrant:String,

	pub implementation:String,

	pub mode:String,
}

/// One `registerSingleton` call whose decorator matches no service fact.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Unresolved {
	pub kind:String,

	pub module:String,

	pub symbol:String,

	pub implementation:String,

	pub mode:String,
}

/// One `registerSingleton` call forwarded through a dynamic helper.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Dynamic {
	pub kind:String,

	pub module:String,

	pub symbol:String,

	pub implementation:String,

	pub mode:String,

	pub reason:String,
}

/// One registration attached to an unused service.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct UnusedRegistration {
	pub registrant:String,

	pub mode:String,

	pub kind:String,
}

/// One zero-dependent service (a prune candidate).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UnusedService {
	pub id:String,

	pub symbol:String,

	pub module:String,

	pub side:String,

	pub registrations:Vec<UnusedRegistration>,
}

/// One consumed service with no statically resolved registrant.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DynamicOnlyService {
	pub id:String,

	pub symbol:String,

	pub module:String,

	pub side:String,

	pub dependents:usize,
}

/// One module in a duplicate id/symbol group.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DuplicateModule {
	pub module:String,

	pub side:String,

	pub dependents:usize,
}

/// One duplicate service id or decorator symbol group.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Duplicate {
	pub value:String,

	pub modules:Vec<DuplicateModule>,
}

/// One service registered by more than one module.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MultiRegistrant {
	pub service:String,

	pub registrants:Vec<String>,
}

/// One `Resolve(InstantiationService, IX)` exposure.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Exposed {
	pub symbol:String,

	pub service:Option<String>,

	pub module:Option<String>,

	pub side:Option<String>,

	pub registered:bool,
}

/// One `.manage(expr)` provider with its derived managed type.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TauriProvider {
	pub file:String,

	pub expression:String,

	#[serde(rename = "type")]
	pub Type:Option<String>,
}

/// One `State<T>` consumer type with no derived `.manage()` provider.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MissingProvider {
	#[serde(rename = "type")]
	pub Type:String,

	pub files:Vec<String>,
}

/// One named finding of the static service-graph check.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Finding {
	pub id:String,

	pub severity:String,

	pub message:String,
}
