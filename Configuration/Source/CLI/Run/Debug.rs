//! # CLI::Run::Debug: Print the resolved policy, the repositories and the manifests.
//!
//! ## Contract
//!
//! - `Fn() -> Type<()>`: the `Debug` verb: Print the resolved policy, the
//!   repositories and the manifests.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::{Error::Result::Type, Root};

/// Print the resolved policy, the repositories and the manifests.
pub fn Fn() -> Type<()> {

	let LandRoot = Root::Fn()?;

	crate::Debug::Fn(&LandRoot)
}
