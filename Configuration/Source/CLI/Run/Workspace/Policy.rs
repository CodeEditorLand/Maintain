//! # CLI::Run::Workspace::Policy: Print the resolved policy: mode, scope roots and chain length.
//!
//! ## Contract
//!
//! - `Fn() -> Type<()>`: the `Policy` verb: Print the resolved policy: mode,
//!   scope roots and chain length.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Contract::Dispatch::Fn`.

use crate::Runtime::Error::Result::Type;

/// Print the resolved policy: mode, scope roots and chain length.
pub fn Fn() -> Type<()> {
	println!("{}", crate::Policy::Describe::Fn(&crate::Policy::Defaults::Fn()));

	Ok(())
}
