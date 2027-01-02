//! # Build::Coordinator::Session::Slot_Lock: poison-tolerant lock of the shared actor-handle slot

/// Lock the shared actor-handle slot, recovering the guard after a poisoned lock.
pub(in crate::Build::Coordinator) fn Fn(
	Slot: &Mutex<Option<ReactorHandle<Command>>>,
) -> std::sync::MutexGuard<'_, Option<ReactorHandle<Command>>> {
	Slot.lock().unwrap_or_else(|Each| Each.into_inner())
}

use std::sync::Mutex;

use ::Reactor::Actor::ReactorHandle;

use crate::Build::Coordinator::Protocol::Command::Enum as Command;
