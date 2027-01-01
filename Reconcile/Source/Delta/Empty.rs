//! # Reconcile::Delta::Empty: is the delta empty?
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> bool`: true when `Missing`, `Extra` and `Changed` are all
//!   empty.
//!
//! ## Limits
//!
//! - Reads the delta only; does not compare files.

impl ReconcileDelta {

	/// True when the receipt satisfies the plan.
	pub fn Empty(&self) -> bool {
		self.Missing.is_empty()

			&& self.Extra.is_empty()

			&& self.Changed.is_empty()
	}
}

use super::ReconcileDelta;
