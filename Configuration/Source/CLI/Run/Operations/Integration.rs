//! # CLI::Run::Operations::Integration: Print the branch state every integration decision reads.
//!
//! ## Contract
//!
//! - `Fn(<Apply>) -> Type<()>`: the `Integration` verb: Print the branch state
//!   every integration decision reads.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Print the branch state every integration decision reads.
pub fn Fn(Apply:bool) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	::Repository::Integration::Fn::Fn(&LandRoot, Apply)
}

use ::Generator::Runtime::Error::Result::Type;
use ::Runtime::Root;
