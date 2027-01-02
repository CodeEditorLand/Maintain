//! # Build::Coordinator::Session::Actor_Slot: shared actor-handle slot used by startup and shutdown

/// Shared slot holding the session actor handle once the actor has spawned.
pub(in crate::Build::Coordinator) type Type =
	Arc<Mutex<Option<ReactorHandle<Command>>>>;

use std::sync::{Arc, Mutex};

use ::Reactor::Actor::ReactorHandle;

use crate::Build::Coordinator::Protocol::Command::Enum as Command;
