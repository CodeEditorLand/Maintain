//! # CLI::Run::Container: Bring up, tear down or inspect the development container stacks.
//!
//! ## Contract
//!
//! - `Fn(<Operation>) -> Type<()>`: the `Container` verb: Bring up, tear down
//!   or inspect the development container stacks.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::{Error::Result::Type, Root};

/// Bring up, tear down or inspect the development container stacks.
pub fn Fn(Operation:crate::Container::Verb::Enum) -> Type<()> {

	let LandRoot = Root::Fn()?;

	crate::Container::Run_Fn(&LandRoot, Operation)
}
