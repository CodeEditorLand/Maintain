//! # Build::Transaction::Guard::Store: The path of the backup this guard created.

impl TransactionGuard {

	/// The path of the backup this guard created.
	pub fn Store(&self) -> &Path { &self.Store }
}

use std::{
	path::{
		Path,
	},
};

use super::TransactionGuard;
