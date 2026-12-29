//! # Runtime::Report::Drained: take every captured record, oldest first

/// Take every captured record, oldest first.
pub fn Fn() -> Vec<Entry> { Pulse::Capture::Drain::Fn() }

use Pulse::Record::Entry::Struct as Entry;
