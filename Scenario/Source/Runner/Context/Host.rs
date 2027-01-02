//! # Scenario::Runner::Context::Host: the loopback host for REPL and CDP
//!
//! ## Contract
//!
//! - `Method`: The loopback host for REPL and CDP (`host` override or
//!   `127.0.0.1`).
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Context`; the parent module owns the shared
//!   contract.

impl Struct {
	/// The loopback host for REPL and CDP.
	pub fn Host(&self) -> String {
		self.Overrides
			.get("host")
			.cloned()
			.unwrap_or_else(|| String::from("127.0.0.1"))
	}
}

use super::Struct;
