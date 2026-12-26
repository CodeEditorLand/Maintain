//! # CLI::Run::Workspace::Build: Build Land from a named profile, or from the configuration CLI.
//!
//! ## Contract
//!
//! - `Fn(<Argument>) -> Type<()>`: the `Build` verb: Build Land from a named
//!   profile, or from the configuration CLI.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Build Land from a named profile, or from the configuration CLI.
pub fn Fn(Argument:crate::CLI::Build::Argument::Struct) -> Type<()> {

	crate::Build::Driver::CLI::Fn(&Argument, Argument.Command.clone())
}

use crate::Runtime::Error::Result::Type;
