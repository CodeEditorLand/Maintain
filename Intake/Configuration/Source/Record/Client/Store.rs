//! # Intake::Record::Client::Store: the knowledge root the exchange publishes into
//!
//! ## Contract
//!
//! - `Struct::Store(&self) -> &Path`: the knowledge root the exchange publishes
//!   into.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record::Client`; the parent module owns the shared
//!   contract.

impl RecordClient {

	/// The knowledge root the exchange publishes into.
	pub fn Store(&self) -> &Path { &self.Store }
}

use std::path::Path;

use super::RecordClient;
