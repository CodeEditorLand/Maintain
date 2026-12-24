//! # Runtime::Walk::Working::Drop: release the pending slot when the guard is dropped

use std::sync::atomic::Ordering;

impl Drop for super::Struct<'_> {
	fn drop(&mut self) { self.0.fetch_sub(1, Ordering::SeqCst); }
}
