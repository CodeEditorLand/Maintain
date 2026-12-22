//! # CLI::Run::Run: Start the development server, or run its configuration CLI.
//!
//! ## Contract
//!
//! - `Fn(<Argument>) -> Type<()>`: the `Run` verb: Start the development
//!   server, or run its configuration CLI.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Start the development server, or run its configuration CLI.
pub fn Fn(Argument:crate::CLI::Run::Argument::Struct) -> Type<()> {

	crate::Run::CLI::Fn(&Argument, Argument.Command.clone())
}
