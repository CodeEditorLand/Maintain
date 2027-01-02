//! # Build::Coordinator::Handle::Inner: actor port and published view shared by handle clones

pub(in crate::Build::Coordinator) struct Struct {
	pub(in crate::Build::Coordinator) Actor: ReactorHandle<Command>,

	pub(in crate::Build::Coordinator) View: Latest<Arc<Snapshot>>,
}

pub mod ImplDrop;

use std::sync::Arc;

use ::Reactor::{Actor::ReactorHandle, Latest};

use crate::Build::Coordinator::{
    Protocol::Command::Enum as Command,
    View::Snapshot::Struct as Snapshot,
};
