//! # Build::Coordinator::Plan::Cancel_Token::Is_Cancelled: whether cancellation has been requested

impl super::Struct {
	/// Whether cancellation has been requested.
	pub fn Is_Cancelled(&self) -> bool { self.Flag.load(Ordering::SeqCst) }
}

use std::sync::atomic::Ordering;
