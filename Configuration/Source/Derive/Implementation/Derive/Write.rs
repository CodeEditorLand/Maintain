//! # Derive::Implementation::Derive::Write: Derive and publish the implementation-state ledger.
//!
//! ## Contract
//!
//! - `Fn(LandRoot, InFlight) -> Result<(), String>`: delegate to
//!   `Rows::Publish`, which probes the declared stage-cache identity and skips
//!   the derivation scan when the recorded `Derived::ImplementationState`
//!   output is current; otherwise it derives the ledger and replaces the typed
//!   rows in `Target/Knowledge.redb`. No JSON artifact is written.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Derive`; the parent module owns the
//!   shared contract.

/// Derive and publish the implementation-state ledger rows.
///
/// # Errors
///
/// Returns `Err` when the derivation fails or the store refuses the rows.
pub fn Fn(LandRoot:&Path, InFlight:&[Flight]) -> Result<(), String> {
	super::Rows::Publish(LandRoot, InFlight).map(|_| ())
}

use std::path::Path;

use crate::Derive::Implementation::Record::State::Flight::Struct as Flight;
