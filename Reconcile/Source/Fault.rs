//! # Reconcile::Fault: why a reconciliation could not be performed
//!
//! ## Contract
//!
//! - `ReconcileFaultEnum`: why a reconciliation could not be performed: `Plan`, `Receipt` and
//!   `Variant`.
//! - `ImplDisplay`: the `Display` message for each fault.
//!
//! ## Limits
//!
//! - Carries a reason string; it never retries.
//!
//! Schema index: this file declares its children and owns `ReconcileFaultEnum`.

pub mod ImplDisplay;

/// Why a reconciliation could not be performed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconcileFaultEnum {

	/// The plan could not be checked or read.
	Plan(String),

	/// The receipt could not be shown or parsed.
	Receipt(String),

	/// The plan and receipt name different variants.
	Variant(String),
}
