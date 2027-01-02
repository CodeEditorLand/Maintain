//! # Build::Coordinator::Test::Gate: deterministic release gate for a blocking fake stage

/// Deterministic release gate for a blocking fake stage; no sleeps.
pub(super) struct Struct {
	Open: Std_Mutex<bool>,

	Signal: Condvar,
}

pub mod New;

pub mod Wait;

pub mod Release;

use std::sync::{Condvar, Mutex as Std_Mutex};
