//! # Runtime::Walk::Working::Drop: release the pending slot when the guard is dropped

impl Drop for super::WalkWorking<'_> {

	fn drop(&mut self) { self.0.fetch_sub(1, Ordering::SeqCst); }
}

use std::sync::atomic::Ordering;
