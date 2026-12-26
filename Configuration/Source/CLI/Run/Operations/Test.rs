//! # CLI::Run::Operations::Test: Run the crate's tests, or scan built output for telemetry.
//!
//! ## Contract
//!
//! - `Fn(<Check>, <DryRun>, <Telemetry>, <Target>) -> Type<()>`: the `Test`
//!   verb: Run the crate's tests, or scan built output for telemetry.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run the crate's tests, or scan built output for telemetry.
pub fn Fn(
	Check:bool,

	DryRun:bool,

	Telemetry:bool,

	Target:Vec<String>,
) -> Type<()> {

	let LandRoot = Root::Fn::Fn()?;

	match Telemetry {
		true => crate::Test::Telemetry::Fn(&LandRoot, &Target, DryRun),

		false => crate::Test::Run::Fn(&LandRoot, Check, DryRun),
	}
}

use crate::Runtime::{Error::Result::Type, Root};
