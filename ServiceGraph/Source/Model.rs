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

	pub imported: String,

	pub from: String,
}

/// One `registerSingleton` call extracted from a workbench module.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Call {

	pub symbol: String,

	pub implementation: String,

	pub mode: String,
}

/// One `serviceCollection.set` / `registerInstance` call.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CollectionCall {

	pub symbol: String,

	pub implementation: String,
}

/// One statically resolved registration.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Registration {

	pub kind: String,

	pub service: String,

	pub symbol: String,

	pub module: String,

	pub side: String,

	pub registrant: String,

	pub implementation: String,

	pub mode: String,
}

/// One `registerSingleton` call whose decorator matches no service fact.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Unresolved {

	pub kind: String,

	pub module: String,

	pub symbol: String,

	pub implementation: String,

	pub mode: String,
}

/// One `registerSingleton` call forwarded through a dynamic helper.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Dynamic {

	pub kind: String,

	pub module: String,

	pub symbol: String,

	pub implementation: String,

	pub mode: String,

	pub reason: String,
}

/// One registration attached to an unused service.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct UnusedRegistration {

	pub registrant: String,

	pub mode: String,

	pub kind: String,
}

/// One zero-dependent service (a prune candidate).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UnusedService {

	pub id: String,

	pub symbol: String,

	pub module: String,

	pub side: String,

	pub registrations: Vec<UnusedRegistration>,
}

/// One consumed service with no statically resolved registrant.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DynamicOnlyService {

	pub id: String,

	pub symbol: String,

	pub module: String,

	pub side: String,

	pub dependents: usize,
}

/// One module in a duplicate id/symbol group.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DuplicateModule {

	pub module: String,

	pub side: String,

	pub dependents: usize,
}

/// One duplicate service id or decorator symbol group.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Duplicate {

	pub value: String,

	pub modules: Vec<DuplicateModule>,
}

/// One service registered by more than one module.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MultiRegistrant {

	pub service: String,

	pub registrants: Vec<String>,
}

/// One `Resolve(InstantiationService, IX)` exposure.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Exposed {

	pub symbol: String,

	pub service: Option<String>,

	pub module: Option<String>,

	pub side: Option<String>,

	pub registered: bool,
}

/// One `.manage(expr)` provider with its derived managed type.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TauriProvider {

	pub file: String,

	pub expression: String,

	#[serde(rename = "type")]
	pub Type: Option<String>,
}

/// One `State<T>` consumer type with no derived `.manage()` provider.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MissingProvider {

	#[serde(rename = "type")]
	pub Type: String,

	pub files: Vec<String>,
}

/// One named finding of the static service-graph check.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Finding {

	pub id: String,

	pub severity: String,

	pub message: String,
}

/// Validates one ImportBinding row: imported is required.
pub fn Validate_ImportBinding(Body: &ImportBinding) -> Result<(), String> {

	if Body.imported.trim().is_empty() {
		return Err(String::from(
			"ServiceGraphImportBinding: imported is required",
		));
	}

	Ok(())
}

// Canonical ServiceGraphImportBinding Container kind (`Body = ImportBinding`).
Carrier::Define_Container_Kind!(
	ImportBindingKind,

	"ServiceGraphImportBinding",

	ImportBinding,

	Columns = ["imported", "from"],

	Validate = Validate_ImportBinding
);

/// Canonical Container row for one ImportBinding.
pub type ImportBindingContainer = Carrier::Row<ImportBindingKind>;

impl ImportBinding {

	/// Wraps this ImportBinding row as one canonical Container row.
	pub fn As_Container(&self) -> ImportBindingContainer {
		ImportBindingContainer::From_Body(
			format!("ServiceGraphImportBinding:{}", self.imported),

			self.clone(),
		)
	}
}

/// Validates one Call row: symbol is required.
pub fn Validate_Call(Body: &Call) -> Result<(), String> {

	if Body.symbol.trim().is_empty() {
		return Err(String::from("ServiceGraphCall: symbol is required"));
	}

	Ok(())
}

// Canonical ServiceGraphCall Container kind (`Body = Call`).
Carrier::Define_Container_Kind!(
	CallKind,

	"ServiceGraphCall",

	Call,

	Columns = ["symbol", "implementation", "mode"],

	Validate = Validate_Call
);

/// Canonical Container row for one Call.
pub type CallContainer = Carrier::Row<CallKind>;

impl Call {

	/// Wraps this Call row as one canonical Container row.
	pub fn As_Container(&self) -> CallContainer {
		CallContainer::From_Body(
			format!("ServiceGraphCall:{}", self.symbol),

			self.clone(),
		)
	}
}

/// Validates one CollectionCall row: symbol is required.
pub fn Validate_CollectionCall(Body: &CollectionCall) -> Result<(), String> {

	if Body.symbol.trim().is_empty() {
		return Err(String::from(
			"ServiceGraphCollectionCall: symbol is required",
		));
	}

	Ok(())
}

// Canonical ServiceGraphCollectionCall Container kind (`Body =
// CollectionCall`).
Carrier::Define_Container_Kind!(
	CollectionCallKind,

	"ServiceGraphCollectionCall",

	CollectionCall,

	Columns = ["symbol", "implementation"],

	Validate = Validate_CollectionCall
);

/// Canonical Container row for one CollectionCall.
pub type CollectionCallContainer = Carrier::Row<CollectionCallKind>;

impl CollectionCall {

	/// Wraps this CollectionCall row as one canonical Container row.
	pub fn As_Container(&self) -> CollectionCallContainer {
		CollectionCallContainer::From_Body(
			format!("ServiceGraphCollectionCall:{}", self.symbol),

			self.clone(),
		)
	}
}

/// Validates one Registration row: kind is required.
pub fn Validate_Registration(Body: &Registration) -> Result<(), String> {

	if Body.kind.trim().is_empty() {
		return Err(String::from("ServiceGraphRegistration: kind is required"));
	}

	Ok(())
}

// Canonical ServiceGraphRegistration Container kind (`Body = Registration`).
Carrier::Define_Container_Kind!(
	RegistrationKind,

	"ServiceGraphRegistration",

	Registration,

	Columns = [
		"kind",

		"service",

		"symbol",

		"module",

		"side",

		"registrant",

		"implementation",

		"mode"
	],

	Validate = Validate_Registration
);

/// Canonical Container row for one Registration.
pub type RegistrationContainer = Carrier::Row<RegistrationKind>;

impl Registration {

	/// Wraps this Registration row as one canonical Container row.
	pub fn As_Container(&self) -> RegistrationContainer {
		RegistrationContainer::From_Body(
			format!("ServiceGraphRegistration:{}", self.kind),

			self.clone(),
		)
	}
}

/// Validates one Unresolved row: kind is required.
pub fn Validate_Unresolved(Body: &Unresolved) -> Result<(), String> {

	if Body.kind.trim().is_empty() {
		return Err(String::from("ServiceGraphUnresolved: kind is required"));
	}

	Ok(())
}

// Canonical ServiceGraphUnresolved Container kind (`Body = Unresolved`).
Carrier::Define_Container_Kind!(
	UnresolvedKind,

	"ServiceGraphUnresolved",

	Unresolved,

	Columns = ["kind", "module", "symbol", "implementation", "mode"],

	Validate = Validate_Unresolved
);

/// Canonical Container row for one Unresolved.
pub type UnresolvedContainer = Carrier::Row<UnresolvedKind>;

impl Unresolved {

	/// Wraps this Unresolved row as one canonical Container row.
	pub fn As_Container(&self) -> UnresolvedContainer {
		UnresolvedContainer::From_Body(
			format!("ServiceGraphUnresolved:{}", self.kind),

			self.clone(),
		)
	}
}

/// Validates one Dynamic row: kind is required.
pub fn Validate_Dynamic(Body: &Dynamic) -> Result<(), String> {

	if Body.kind.trim().is_empty() {
		return Err(String::from("ServiceGraphDynamic: kind is required"));
	}

	Ok(())
}

// Canonical ServiceGraphDynamic Container kind (`Body = Dynamic`).
Carrier::Define_Container_Kind!(
	DynamicKind,

	"ServiceGraphDynamic",

	Dynamic,

	Columns = ["kind", "module", "symbol", "implementation", "mode", "reason"],

	Validate = Validate_Dynamic
);

/// Canonical Container row for one Dynamic.
pub type DynamicContainer = Carrier::Row<DynamicKind>;

impl Dynamic {

	/// Wraps this Dynamic row as one canonical Container row.
	pub fn As_Container(&self) -> DynamicContainer {
		DynamicContainer::From_Body(
			format!("ServiceGraphDynamic:{}", self.kind),

			self.clone(),
		)
	}
}

/// Validates one UnusedRegistration row: registrant is required.
pub fn Validate_UnusedRegistration(
	Body: &UnusedRegistration,
) -> Result<(), String> {

	if Body.registrant.trim().is_empty() {
		return Err(String::from(
			"ServiceGraphUnusedRegistration: registrant is required",
		));
	}

	Ok(())
}

// Canonical ServiceGraphUnusedRegistration Container kind (`Body =
// UnusedRegistration`).
Carrier::Define_Container_Kind!(
	UnusedRegistrationKind,

	"ServiceGraphUnusedRegistration",

	UnusedRegistration,

	Columns = ["registrant", "mode", "kind"],

	Validate = Validate_UnusedRegistration
);

/// Canonical Container row for one UnusedRegistration.
pub type UnusedRegistrationContainer = Carrier::Row<UnusedRegistrationKind>;

impl UnusedRegistration {

	/// Wraps this UnusedRegistration row as one canonical Container row.
	pub fn As_Container(&self) -> UnusedRegistrationContainer {
		UnusedRegistrationContainer::From_Body(
			format!("ServiceGraphUnusedRegistration:{}", self.registrant),

			self.clone(),
		)
	}
}

/// Validates one UnusedService row: id is required.
pub fn Validate_UnusedService(Body: &UnusedService) -> Result<(), String> {

	if Body.id.trim().is_empty() {
		return Err(String::from("ServiceGraphUnusedService: id is required"));
	}

	Ok(())
}

// Canonical ServiceGraphUnusedService Container kind (`Body = UnusedService`).
Carrier::Define_Container_Kind!(
	UnusedServiceKind,

	"ServiceGraphUnusedService",

	UnusedService,

	Columns = ["id", "symbol", "module", "side", "registrations"],

	Validate = Validate_UnusedService
);

/// Canonical Container row for one UnusedService.
pub type UnusedServiceContainer = Carrier::Row<UnusedServiceKind>;

impl UnusedService {

	/// Wraps this UnusedService row as one canonical Container row.
	pub fn As_Container(&self) -> UnusedServiceContainer {
		UnusedServiceContainer::From_Body(
			format!("ServiceGraphUnusedService:{}", self.id),

			self.clone(),
		)
	}
}

/// Validates one DynamicOnlyService row: id is required.
pub fn Validate_DynamicOnlyService(
	Body: &DynamicOnlyService,
) -> Result<(), String> {

	if Body.id.trim().is_empty() {
		return Err(String::from(
			"ServiceGraphDynamicOnlyService: id is required",
		));
	}

	Ok(())
}

// Canonical ServiceGraphDynamicOnlyService Container kind (`Body =
// DynamicOnlyService`).
Carrier::Define_Container_Kind!(
	DynamicOnlyServiceKind,

	"ServiceGraphDynamicOnlyService",

	DynamicOnlyService,

	Columns = ["id", "symbol", "module", "side", "dependents"],

	Validate = Validate_DynamicOnlyService
);

/// Canonical Container row for one DynamicOnlyService.
pub type DynamicOnlyServiceContainer = Carrier::Row<DynamicOnlyServiceKind>;

impl DynamicOnlyService {

	/// Wraps this DynamicOnlyService row as one canonical Container row.
	pub fn As_Container(&self) -> DynamicOnlyServiceContainer {
		DynamicOnlyServiceContainer::From_Body(
			format!("ServiceGraphDynamicOnlyService:{}", self.id),

			self.clone(),
		)
	}
}

/// Validates one DuplicateModule row: module is required.
pub fn Validate_DuplicateModule(Body: &DuplicateModule) -> Result<(), String> {

	if Body.module.trim().is_empty() {
		return Err(String::from(
			"ServiceGraphDuplicateModule: module is required",
		));
	}

	Ok(())
}

// Canonical ServiceGraphDuplicateModule Container kind (`Body =
// DuplicateModule`).
Carrier::Define_Container_Kind!(
	DuplicateModuleKind,

	"ServiceGraphDuplicateModule",

	DuplicateModule,

	Columns = ["module", "side", "dependents"],

	Validate = Validate_DuplicateModule
);

/// Canonical Container row for one DuplicateModule.
pub type DuplicateModuleContainer = Carrier::Row<DuplicateModuleKind>;

impl DuplicateModule {

	/// Wraps this DuplicateModule row as one canonical Container row.
	pub fn As_Container(&self) -> DuplicateModuleContainer {
		DuplicateModuleContainer::From_Body(
			format!("ServiceGraphDuplicateModule:{}", self.module),

			self.clone(),
		)
	}
}

/// Validates one Duplicate row: value is required.
pub fn Validate_Duplicate(Body: &Duplicate) -> Result<(), String> {

	if Body.value.trim().is_empty() {
		return Err(String::from("ServiceGraphDuplicate: value is required"));
	}

	Ok(())
}

// Canonical ServiceGraphDuplicate Container kind (`Body = Duplicate`).
Carrier::Define_Container_Kind!(
	DuplicateKind,

	"ServiceGraphDuplicate",

	Duplicate,

	Columns = ["value", "modules"],

	Validate = Validate_Duplicate
);

/// Canonical Container row for one Duplicate.
pub type DuplicateContainer = Carrier::Row<DuplicateKind>;

impl Duplicate {

	/// Wraps this Duplicate row as one canonical Container row.
	pub fn As_Container(&self) -> DuplicateContainer {
		DuplicateContainer::From_Body(
			format!("ServiceGraphDuplicate:{}", self.value),

			self.clone(),
		)
	}
}

/// Validates one MultiRegistrant row: service is required.
pub fn Validate_MultiRegistrant(Body: &MultiRegistrant) -> Result<(), String> {

	if Body.service.trim().is_empty() {
		return Err(String::from(
			"ServiceGraphMultiRegistrant: service is required",
		));
	}

	Ok(())
}

// Canonical ServiceGraphMultiRegistrant Container kind (`Body =
// MultiRegistrant`).
Carrier::Define_Container_Kind!(
	MultiRegistrantKind,

	"ServiceGraphMultiRegistrant",

	MultiRegistrant,

	Columns = ["service", "registrants"],

	Validate = Validate_MultiRegistrant
);

/// Canonical Container row for one MultiRegistrant.
pub type MultiRegistrantContainer = Carrier::Row<MultiRegistrantKind>;

impl MultiRegistrant {

	/// Wraps this MultiRegistrant row as one canonical Container row.
	pub fn As_Container(&self) -> MultiRegistrantContainer {
		MultiRegistrantContainer::From_Body(
			format!("ServiceGraphMultiRegistrant:{}", self.service),

			self.clone(),
		)
	}
}

/// Validates one Exposed row: symbol is required.
pub fn Validate_Exposed(Body: &Exposed) -> Result<(), String> {

	if Body.symbol.trim().is_empty() {
		return Err(String::from("ServiceGraphExposed: symbol is required"));
	}

	Ok(())
}

// Canonical ServiceGraphExposed Container kind (`Body = Exposed`).
Carrier::Define_Container_Kind!(
	ExposedKind,

	"ServiceGraphExposed",

	Exposed,

	Columns = ["symbol", "service", "module", "side", "registered"],

	Validate = Validate_Exposed
);

/// Canonical Container row for one Exposed.
pub type ExposedContainer = Carrier::Row<ExposedKind>;

impl Exposed {

	/// Wraps this Exposed row as one canonical Container row.
	pub fn As_Container(&self) -> ExposedContainer {
		ExposedContainer::From_Body(
			format!("ServiceGraphExposed:{}", self.symbol),

			self.clone(),
		)
	}
}

/// Validates one TauriProvider row: file is required.
pub fn Validate_TauriProvider(Body: &TauriProvider) -> Result<(), String> {

	if Body.file.trim().is_empty() {
		return Err(String::from(
			"ServiceGraphTauriProvider: file is required",
		));
	}

	Ok(())
}

// Canonical ServiceGraphTauriProvider Container kind (`Body = TauriProvider`).
Carrier::Define_Container_Kind!(
	TauriProviderKind,

	"ServiceGraphTauriProvider",

	TauriProvider,

	Columns = ["file", "expression", "Type"],

	Validate = Validate_TauriProvider
);

/// Canonical Container row for one TauriProvider.
pub type TauriProviderContainer = Carrier::Row<TauriProviderKind>;

impl TauriProvider {

	/// Wraps this TauriProvider row as one canonical Container row.
	pub fn As_Container(&self) -> TauriProviderContainer {
		TauriProviderContainer::From_Body(
			format!("ServiceGraphTauriProvider:{}", self.file),

			self.clone(),
		)
	}
}

/// Validates one MissingProvider row: Type is required.
pub fn Validate_MissingProvider(Body: &MissingProvider) -> Result<(), String> {

	if Body.Type.trim().is_empty() {
		return Err(String::from(
			"ServiceGraphMissingProvider: Type is required",
		));
	}

	Ok(())
}

// Canonical ServiceGraphMissingProvider Container kind (`Body =
// MissingProvider`).
Carrier::Define_Container_Kind!(
	MissingProviderKind,

	"ServiceGraphMissingProvider",

	MissingProvider,

	Columns = ["Type", "files"],

	Validate = Validate_MissingProvider
);

/// Canonical Container row for one MissingProvider.
pub type MissingProviderContainer = Carrier::Row<MissingProviderKind>;

impl MissingProvider {

	/// Wraps this MissingProvider row as one canonical Container row.
	pub fn As_Container(&self) -> MissingProviderContainer {
		MissingProviderContainer::From_Body(
			format!("ServiceGraphMissingProvider:{}", self.Type),

			self.clone(),
		)
	}
}

/// Validates one Finding row: id is required.
pub fn Validate_Finding(Body: &Finding) -> Result<(), String> {

	if Body.id.trim().is_empty() {
		return Err(String::from("ServiceGraphFinding: id is required"));
	}

	Ok(())
}

// Canonical ServiceGraphFinding Container kind (`Body = Finding`).
Carrier::Define_Container_Kind!(
	FindingKind,

	"ServiceGraphFinding",

	Finding,

	Columns = ["id", "severity", "message"],

	Validate = Validate_Finding
);

/// Canonical Container row for one Finding.
pub type FindingContainer = Carrier::Row<FindingKind>;

impl Finding {

	/// Wraps this Finding row as one canonical Container row.
	pub fn As_Container(&self) -> FindingContainer {
		FindingContainer::From_Body(
			format!("ServiceGraphFinding:{}", self.id),

			self.clone(),
		)
	}
}
