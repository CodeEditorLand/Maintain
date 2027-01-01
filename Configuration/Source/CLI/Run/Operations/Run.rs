//! # CLI::Run::Operations::Run: Start the development server, or run its configuration CLI.
//!
//! ## Contract
//!
//! - `Fn(<Argument>) -> Type<()>`: the `Run` verb: Start the development
//!   server, or run its configuration CLI.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Start the development server, or run its configuration CLI.
pub fn Fn(
	Argument: crate::CLI::Run::Contract::Argument::ContractArgumentRow,
) -> ErrorResultType<()> {
	crate::Run::Setup::CLI::Fn(&Argument, Argument.Command.clone())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
