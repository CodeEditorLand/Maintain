//! # Build::Coordinator::Entry::Start: spawn one build-stage coordinator session over a caller-supplied runner

/// Spawn one build-stage coordinator session over a caller-supplied runner.
///
/// `Sink` receives typed transition events in outbox order.
pub fn Fn(
	Options: Options,

	Runner: Runner,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	Start_With_Clock(
		Options,
		Arc::new(Hosted::Time::System_Clock::New()),
		Runner,
		Sink,
	)
}

use std::sync::Arc;

use crate::Build::Coordinator::{
    Entry::Start_With_Clock::Fn as Start_With_Clock,
    Handle::Struct as Handle,
    Plan::Runner::Type as Runner,
    Protocol::Event::Enum as Event,
    View::Options::Struct as Options,
};
