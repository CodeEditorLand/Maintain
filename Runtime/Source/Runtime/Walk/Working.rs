//! # Runtime::Walk::Working: releases one directory's slot in `Pending`, even on an unwind
//!
//! ## Contract
//!
//! - `WalkWorking`: a guard holding the walk's `Pending` counter; dropping it
//!   decrements the counter.
//! - `Drop`: decrements `Pending` with `Ordering::SeqCst` so a waiting worker
//!   sees the released slot.
//!
//! ## Limits
//!
//! - Does not touch any other state; it only releases the pending slot.
//!
//! Schema index: `Working` declares its struct and its `Drop` implementation.

#[path = "Working/Drop.rs"]
pub mod Drop;

/// Releases one directory's slot in `Pending`, even on an unwind.
pub(super) struct WalkWorking<'A>(pub(super) &'A AtomicUsize);

use std::sync::atomic::AtomicUsize;
