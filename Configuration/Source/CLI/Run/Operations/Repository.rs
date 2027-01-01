//! # CLI::Run::Operations::Repository: Inspect or repair the git repositories of the tree.
//!
//! ## Contract
//!
//! - `Fn(<Operation>, <DryRun>, <Name>, <Tree>) -> Type<()>`: the `Repository`
//!   verb: Inspect or repair the git repositories of the tree.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Inspect or repair the git repositories of the tree.
pub fn Fn(
	Operation: Repository::Read::Command::Verb::CommandVerbEnum,

	DryRun: bool,

	Name: Option<String>,

	Tree: bool,
) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	// The operation acts on the repository the working directory is
	// in, unless `--Tree` asks for every repository below the root.
	// The policy is read from the Land root either way.
	let Scope = match Tree {
		true => LandRoot.clone(),

		false => {
			::Repository::Read::Locate::Open::Fn(
				&std::env::current_dir().map_err(
					::Generator::Runtime::Error::RuntimeErrorEnum::IO,
				)?,
			)?
			.Path
		},
	};

	::Repository::Read::Command::Run::Fn(
		&Scope,
		Tree,
		Operation,
		DryRun,
		Name.as_deref(),
	)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
