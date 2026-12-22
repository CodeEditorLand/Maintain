//! # CLI::Run::Scopes: List every manifest the policy lets the update pass see.
//!
//! ## Contract
//!
//! - `Fn() -> Type<()>`: the `Scopes` verb: List every manifest the policy lets
//!   the update pass see.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::{Error::Result::Type, Root};

/// List every manifest the policy lets the update pass see.
pub fn Fn() -> Type<()> {

	let LandRoot = Root::Fn()?;

	let Resolved = crate::Policy::Defaults::Fn();

	crate::Policy::Scope::Show::Fn(&LandRoot, &Resolved, None)
}
