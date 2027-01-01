//! # CLI::Run::Workspace::Policy: Print the resolved policy: mode, scope roots and chain length.
//!
//! ## Contract
//!
//! - `Fn() -> Type<()>`: the `Policy` verb: Print the resolved policy: mode,
//!   scope roots and chain length.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Print the resolved policy: mode, scope roots and chain length.
pub fn Fn() -> ErrorResultType<()> {

	println!("{}", crate::Policy::Describe::Fn(&crate::Policy::Defaults::Fn()));

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
