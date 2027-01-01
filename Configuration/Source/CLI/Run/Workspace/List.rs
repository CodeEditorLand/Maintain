//! # CLI::Run::Workspace::List: List every crate and package with its name and version.
//!
//! ## Contract
//!
//! - `Fn(<Fork>, <Org>, <DryRun>) -> Type<()>`: the `List` verb: List every
//!   crate and package with its name and version.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// List every crate and package with its name and version.
pub fn Fn(Fork: bool, Org: String, DryRun: bool) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	match Fork {
		true => crate::Inventory::Fork::Fn(&LandRoot, &Org, DryRun),

		false => {
			let Resolved = crate::Policy::Defaults::Fn();

			crate::Inventory::Manifest::Fn(&LandRoot, &Resolved)
		},
	}
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
