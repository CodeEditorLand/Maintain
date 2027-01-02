//! # Build::Coordinator::Session::Owner::View::Record: append one row to the bounded outcome ledger

impl super::super::Struct {
	/// Append one row to the bounded outcome ledger.
	pub(in crate::Build::Coordinator::Session::Owner) fn Record(
		&mut self,

		Record: Record,
	) {
		let _ = self.Ledger.push(Record);
	}
}

use crate::Build::Coordinator::Outcome::Record::Struct as Record;
