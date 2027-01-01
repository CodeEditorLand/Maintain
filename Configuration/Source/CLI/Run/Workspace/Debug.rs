//! # CLI::Run::Workspace::Debug: Print the resolved policy, the repositories and the manifests.
//!
//! ## Contract
//!
//! - `Fn() -> Type<()>`: the `Debug` verb: Print the resolved policy, the
//!   repositories and the manifests.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Print the resolved policy, the repositories and the manifests.
pub fn Fn() -> ErrorResultType<()> {

	let LandRoot = Root::Fn::Fn()?;

	crate::Debug::Fn::Fn(&LandRoot)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Root;
