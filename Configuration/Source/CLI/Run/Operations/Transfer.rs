//! # CLI::Run::Operations::Transfer: Copy a tree, or move a repository between organisations.
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Destination>, <Repository>, <SourceOrg>, <DestinationOrg>,
//!   <DryRun>, <Apply>) -> Type<()>`: the `Transfer` verb: Copy a tree, or move
//!   a repository between organisations.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Copy a tree, or move a repository between organisations.
pub fn Fn(
	Source:Option<String>,

	Destination:Option<String>,

	Repository:Vec<String>,

	SourceOrg:String,

	DestinationOrg:Option<String>,

	DryRun:bool,

	Apply:bool,
) -> ErrorResultType<()> {

	let LandRoot = Root::Fn::Fn()?;

	match Repository.is_empty() {
		false => {
			let DestinationOrg = M!(DestinationOrg |> Default);

			::Transfer::Repository::Fn(
				&LandRoot,

				&SourceOrg,

				&DestinationOrg,

				&Repository,

				DryRun || !Apply,
			)
		},

		true => {
			let Source = M!(Source |> Default);

			let Destination = M!(Destination |> Default);

			::Transfer::Copy::Fn(
				std::path::Path::new(&Source),

				std::path::Path::new(&Destination),

				DryRun,

				Apply,
			)
		},
	}
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Root;
