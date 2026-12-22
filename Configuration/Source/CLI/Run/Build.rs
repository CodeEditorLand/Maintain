//! # CLI::Run::Build: Build Land from a named profile, or from the configuration CLI.
//!
//! ## Contract
//!
//! - `Fn(<Argument>) -> Type<()>`: the `Build` verb: Build Land from a named
//!   profile, or from the configuration CLI.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::Error::Result::Type;

/// Build Land from a named profile, or from the configuration CLI.
pub fn Fn(Argument:crate::CLI::Build::Struct) -> Type<()> {

	crate::Build::CLI::Fn(&Argument, Argument.Command.clone())
}
