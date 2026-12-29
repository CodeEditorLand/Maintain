//! # CLI::Run::Workspace::Scopes: List every manifest the policy lets the update pass see.
//!
//! ## Contract
//!
//! - `Fn() -> Type<()>`: the `Scopes` verb: List every manifest the policy lets
//!   the update pass see.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// List every manifest the policy lets the update pass see.
pub fn Fn() -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Resolved = crate::Policy::Defaults::Fn();

	crate::Policy::Scope::Show::Fn(&LandRoot, &Resolved, None)
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
