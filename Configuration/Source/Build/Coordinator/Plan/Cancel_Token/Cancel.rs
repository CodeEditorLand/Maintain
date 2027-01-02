//! # Build::Coordinator::Plan::Cancel_Token::Cancel: request cancellation idempotently

impl super::Struct {
	/// Request cancellation; idempotent.
	pub fn Cancel(&self) { self.Flag.store(true, Ordering::SeqCst); }
}

use std::sync::atomic::Ordering;
