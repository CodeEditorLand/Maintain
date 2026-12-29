//! # CLI::Run::Workspace::Container: Bring up, tear down or inspect the development container stacks.
//!
//! ## Contract
//!
//! - `Fn(<Operation>) -> Type<()>`: the `Container` verb: Bring up, tear down
//!   or inspect the development container stacks.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Bring up, tear down or inspect the development container stacks.
pub fn Fn(Operation:crate::Container::Verb::Enum) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	crate::Container::Run::Fn(&LandRoot, Operation)
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
