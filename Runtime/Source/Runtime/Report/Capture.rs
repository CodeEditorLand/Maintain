//! # Runtime::Report::Capture: capture one record into the development telemetry ring

/// Capture one record into the development telemetry ring.
pub fn Fn(Record: Word, Field: &[&str]) {
	Pulse::Capture::Fn::Fn(Record, Field);
}

use Evidential::Record::Word::Enum::RecordWord as Word;
