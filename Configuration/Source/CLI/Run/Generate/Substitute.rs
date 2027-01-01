//! # CLI::Run::Generate::Substitute: Run the substitution procedure (`Procedure/Substitute`) for one service.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <DryRun>) -> Type<()>`: the `Substitute` verb: Run the
//!   substitution procedure (`Procedure/Substitute`) for one service.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run the substitution procedure (`Procedure/Substitute`) for one service.
pub fn Fn(Service: String, DryRun: bool) -> ErrorResultType<()> {
	crate::Build::Driver::Substitute::Pipeline::CLI::Fn(&Service, DryRun)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
