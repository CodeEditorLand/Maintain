//! # Scenario::Runner::Context::Port: one numeric port override with a default
//!
//! ## Contract
//!
//! - `Method`: One numeric port override with a default (`Key` override parsed
//!   as `u16`).
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Context`; the parent module owns the shared
//!   contract.

impl Struct {
	/// One numeric port override with a default.
	pub fn Port(&self, Key: &str, Default: u16) -> u16 {
		self.Overrides
			.get(Key)
			.and_then(|Value| Value.parse::<u16>().ok())
			.unwrap_or(Default)
	}
}

use super::Struct;
