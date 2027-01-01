//! # Build::Transaction::Guard::Path: The path of the file this guard protects.

impl TransactionGuard {

	/// The path of the file this guard protects.
	pub fn Path(&self) -> &Path { &self.Path }
}

use std::{
	path::{
		Path,
	},
};

use super::TransactionGuard;
