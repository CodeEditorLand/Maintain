//! # TelemetryStack::Verb: the four stack operations
//!
//! ## Contract
//!
//! - `TelemetryStackVerbEnum`: the four container stack operations: `Up`, `Down`, `ConsoleUp` and
//!   `ConsoleDown`.
//!
//! ## Limits
//!
//! - A value enum only; `Run::Fn` maps each operation to its compose file and
//!   action.

/// The telemetry stack operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum TelemetryStackVerbEnum {

	/// Bring the Jaeger telemetry stack up.
	#[value(name = "Up")]
	Up,

	/// Tear the Jaeger telemetry stack down.
	#[value(name = "Down")]
	Down,

	/// Bring the Console collector stack up.
	#[value(name = "ConsoleUp")]
	ConsoleUp,

	/// Tear the Console collector stack down.
	#[value(name = "ConsoleDown")]
	ConsoleDown,
}

use clap::ValueEnum;
