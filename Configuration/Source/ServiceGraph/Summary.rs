//! # ServiceGraph::Summary: serializable counts of one validation
//!
//! ## Contract
//!
//! - `Struct`: `facts`, `workbench`, `bag` and `tauri` counts with the exact
//!   camelCase field names of the report; derives `serde::Serialize`.
//!
//! ## Limits
//!
//! - Counts only; no graph rows.

/// Facts counts.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FactsSummary {

	pub services:usize,

	pub uniqueServiceIDs:usize,

	pub consumers:usize,
}

/// Workbench DI counts.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WorkbenchSummary {

	pub files:usize,

	pub registrations:usize,

	pub registerSingleton:usize,

	pub collectionSet:usize,

	pub distinctRegistered:usize,

	pub unresolved:usize,

	pub dynamic:usize,

	pub exposedResolved:usize,

	pub exposedRegistered:usize,

	pub exposedUnregistered:usize,

	pub unused:usize,

	pub unusedRegistered:usize,

	pub dynamicOnly:usize,

	pub duplicateIDs:usize,

	pub duplicateSymbols:usize,

	pub multiRegistrant:usize,
}

/// Bag counts.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BagSummary {

	pub declared:usize,

	pub populated:usize,

	pub read:usize,

	pub undeclaredReads:usize,

	pub unpopulatedReads:usize,

	pub declaredNotPopulated:usize,

	pub unreadAccessorKeys:usize,
}

/// Tauri managed-state counts.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TauriSummary {

	pub manageCalls:usize,

	pub derivedManagedTypes:usize,

	pub stateConsumerTypes:usize,

	pub stateConsumerFiles:usize,

	pub missingProviders:usize,

	pub unresolvedProviders:usize,

	pub managedWithoutConsumers:usize,
}

/// Summary counts of one validation result.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Struct {

	pub facts:FactsSummary,

	pub workbench:WorkbenchSummary,

	pub bag:BagSummary,

	pub tauri:TauriSummary,
}
