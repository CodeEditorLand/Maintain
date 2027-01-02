//! # Build::Coordinator::Test::Gate::New: build a closed deterministic release gate

impl super::Struct {
	/// Build a closed deterministic release gate.
	pub(in crate::Build::Coordinator::Test) fn New() -> Arc<Self> {
		Arc::new(Gate {
			Open: Std_Mutex::new(false),
			Signal: Condvar::new(),
		})
	}
}

use std::sync::{Arc, Condvar, Mutex as Std_Mutex};

use super::Struct as Gate;
