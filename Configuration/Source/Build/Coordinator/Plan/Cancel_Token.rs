//! # Build::Coordinator::Plan::Cancel_Token: cooperative cancellation flag owned by one run

/// Cooperative cancellation flag owned by one run and handed to each stage
/// body through `Invocation::Token`.
#[derive(Clone, Debug, Default)]
pub struct Struct {
	Flag: Arc<AtomicBool>,
}

pub mod Cancel;
pub mod Is_Cancelled;
pub mod New;

use std::sync::{Arc, atomic::AtomicBool};
