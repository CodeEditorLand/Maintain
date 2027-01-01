//! # CLI::Run::Workspace::TelemetryStack: Bring up, tear down or inspect the development telemetry stacks.
//!
//! ## Contract
//!
//! - `Fn(<Operation>) -> Type<()>`: the `TelemetryStack` verb: Bring up, tear
//!   down or inspect the development telemetry stacks.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Bring up, tear down or inspect the development telemetry stacks.
pub fn Fn(
	Operation: ::TelemetryStack::Verb::TelemetryStackVerbEnum,
) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	::TelemetryStack::Run::Fn(&LandRoot, Operation)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
