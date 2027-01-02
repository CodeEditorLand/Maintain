//! # Build::Coordinator::Entry::Start_With_Clock: spawn one build-stage coordinator session over an injected clock

/// Spawn one build-stage coordinator session over an injected clock.
pub fn Fn(
	Options: Options,

	Clock: Arc<dyn Hosted::Time::Clock>,

	Runner: Runner,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	Launch(Options, Clock, Runner, Sink)
}

use std::sync::Arc;

use crate::Build::Coordinator::{
    Entry::Launch::Fn as Launch,
    Handle::Struct as Handle,
    Plan::Runner::Type as Runner,
    Protocol::Event::Enum as Event,
    View::Options::Struct as Options,
};
