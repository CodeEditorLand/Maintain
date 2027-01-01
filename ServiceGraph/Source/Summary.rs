//! # ServiceGraph::Summary: serializable counts of one validation
//!
//! ## Contract
//!
//! - `ServiceGraphSummaryRow`: `facts`, `workbench`, `bag` and `tauri` counts with the exact
//!   camelCase field names of the report; derives `serde::Serialize`.
//!
//! ## Limits
//!
//! - Counts only; no graph rows.

/// Facts counts.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FactsSummary {

	pub services: usize,

	pub uniqueServiceIDs: usize,

	pub consumers: usize,
}

/// Workbench DI counts.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WorkbenchSummary {

	pub files: usize,

	pub registrations: usize,

	pub registerSingleton: usize,

	pub collectionSet: usize,

	pub distinctRegistered: usize,

	pub unresolved: usize,

	pub dynamic: usize,

	pub exposedResolved: usize,

	pub exposedRegistered: usize,

	pub exposedUnregistered: usize,

	pub unused: usize,

	pub unusedRegistered: usize,

	pub dynamicOnly: usize,

	pub duplicateIDs: usize,

	pub duplicateSymbols: usize,

	pub multiRegistrant: usize,
}

/// Bag counts.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BagSummary {

	pub declared: usize,

	pub populated: usize,

	pub read: usize,

	pub undeclaredReads: usize,

	pub unpopulatedReads: usize,

	pub declaredNotPopulated: usize,

	pub unreadAccessorKeys: usize,
}

/// Tauri managed-state counts.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TauriSummary {

	pub manageCalls: usize,

	pub derivedManagedTypes: usize,

	pub stateConsumerTypes: usize,

	pub stateConsumerFiles: usize,

	pub missingProviders: usize,

	pub unresolvedProviders: usize,

	pub managedWithoutConsumers: usize,
}

/// Summary counts of one validation result.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ServiceGraphSummaryRow {

	pub facts: FactsSummary,

	pub workbench: WorkbenchSummary,

	pub bag: BagSummary,

	pub tauri: TauriSummary,
}

// Canonical ServiceGraphFactsSummary Container kind (`Body = FactsSummary`).
Carrier::Define_Container_Kind!(
	FactsSummaryKind,

	"ServiceGraphFactsSummary",

	FactsSummary,

	Columns = ["services", "uniqueServiceIDs", "consumers"]
);

/// Canonical Container row for one FactsSummary.
pub type FactsSummaryContainer = Carrier::Row<FactsSummaryKind>;

impl FactsSummary {

	/// Wraps this FactsSummary row as one canonical Container row.
	pub fn As_Container(&self) -> FactsSummaryContainer {
		FactsSummaryContainer::From_Body(
			format!("ServiceGraphFactsSummary:{}", self.services),

			self.clone(),
		)
	}
}

// Canonical ServiceGraphWorkbenchSummary Container kind (`Body =
// WorkbenchSummary`).
Carrier::Define_Container_Kind!(
	WorkbenchSummaryKind,

	"ServiceGraphWorkbenchSummary",

	WorkbenchSummary,

	Columns = [
		"files",

		"registrations",

		"registerSingleton",

		"collectionSet",

		"distinctRegistered",

		"unresolved",

		"dynamic",

		"exposedResolved",

		"exposedRegistered",

		"exposedUnregistered",

		"unused",

		"unusedRegistered",

		"dynamicOnly",

		"duplicateIDs",

		"duplicateSymbols",

		"multiRegistrant"
	]
);

/// Canonical Container row for one WorkbenchSummary.
pub type WorkbenchSummaryContainer = Carrier::Row<WorkbenchSummaryKind>;

impl WorkbenchSummary {

	/// Wraps this WorkbenchSummary row as one canonical Container row.
	pub fn As_Container(&self) -> WorkbenchSummaryContainer {
		WorkbenchSummaryContainer::From_Body(
			format!("ServiceGraphWorkbenchSummary:{}", self.files),

			self.clone(),
		)
	}
}

// Canonical ServiceGraphBagSummary Container kind (`Body = BagSummary`).
Carrier::Define_Container_Kind!(
	BagSummaryKind,

	"ServiceGraphBagSummary",

	BagSummary,

	Columns = [
		"declared",

		"populated",

		"read",

		"undeclaredReads",

		"unpopulatedReads",

		"declaredNotPopulated",

		"unreadAccessorKeys"
	]
);

/// Canonical Container row for one BagSummary.
pub type BagSummaryContainer = Carrier::Row<BagSummaryKind>;

impl BagSummary {

	/// Wraps this BagSummary row as one canonical Container row.
	pub fn As_Container(&self) -> BagSummaryContainer {
		BagSummaryContainer::From_Body(
			format!("ServiceGraphBagSummary:{}", self.declared),

			self.clone(),
		)
	}
}

// Canonical ServiceGraphTauriSummary Container kind (`Body = TauriSummary`).
Carrier::Define_Container_Kind!(
	TauriSummaryKind,

	"ServiceGraphTauriSummary",

	TauriSummary,

	Columns = [
		"manageCalls",

		"derivedManagedTypes",

		"stateConsumerTypes",

		"stateConsumerFiles",

		"missingProviders",

		"unresolvedProviders",

		"managedWithoutConsumers"
	]
);

/// Canonical Container row for one TauriSummary.
pub type TauriSummaryContainer = Carrier::Row<TauriSummaryKind>;

impl TauriSummary {

	/// Wraps this TauriSummary row as one canonical Container row.
	pub fn As_Container(&self) -> TauriSummaryContainer {
		TauriSummaryContainer::From_Body(
			format!("ServiceGraphTauriSummary:{}", self.manageCalls),

			self.clone(),
		)
	}
}

// Canonical ServiceGraphServiceGraphSummaryRow Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	ServiceGraphSummaryRowKind,

	"ServiceGraphServiceGraphSummaryRow",

	ServiceGraphSummaryRow,

	Columns = ["facts", "workbench", "bag", "tauri"]
);

/// Canonical Container row for one ServiceGraphSummaryRow.
pub type ServiceGraphSummaryRowContainer =
	Carrier::Row<ServiceGraphSummaryRowKind>;

impl ServiceGraphSummaryRow {

	/// Wraps this ServiceGraphSummaryRow row as one canonical Container row.
	pub fn As_Container(&self) -> ServiceGraphSummaryRowContainer {
		ServiceGraphSummaryRowContainer::From_Body(
			String::from("ServiceGraphServiceGraphSummaryRow"),

			self.clone(),
		)
	}
}
