//! # Scenario::Runner::State::Cleanup: release every resource in reverse acquisition order
//!
//! ## Contract
//!
//! - `Method`: Releases every resource in reverse acquisition order: REPL and
//!   CDP clients close, the launched packaged process terminates, then owned
//!   processes, leases, extension fixtures and snapshots, workspace fixtures
//!   and Git fixtures clear.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::State`; the parent module owns the shared
//!   contract.

impl Struct {
	/// Releases every resource in reverse acquisition order.
	pub(in crate::Runner) fn Cleanup(&mut self) {
		if let Some(mut Client) = self.Repl.take() {
			Client.Close();
		}

		if let Some(mut Client) = self.CDP.take() {
			Client.Close();
		}

		if let Some(mut Launched) = self.Launched.take() {
			Launched.Terminate();
		}

		self.Owned.clear();

		self.Leases.clear();

		self.Extension_Fixtures.clear();

		self.Extension_Snapshots.clear();

		self.Fixtures.clear();

		self.Git_Fixtures.clear();
	}
}

use super::Struct;
