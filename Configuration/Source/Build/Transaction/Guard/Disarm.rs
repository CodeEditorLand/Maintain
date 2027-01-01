//! # Build::Transaction::Guard::Disarm: Keep the modified file and delete the backup.

impl TransactionGuard {

	/// Keep the modified file and delete the backup.
	pub fn Disarm(&mut self) {
		self.Armed = false;

		match self.Active && self.Store.exists() {
			true => {
				let _ = fs::remove_file(&self.Store);
			},

			false => {},
		}
	}
}

use std::{
	fs,
};

use super::TransactionGuard;
