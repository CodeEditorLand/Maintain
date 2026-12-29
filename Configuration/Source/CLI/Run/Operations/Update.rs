//! # CLI::Run::Operations::Update: Plan, apply or inspect the dependency update of the tree.
//!
//! ## Contract
//!
//! - `Fn(<Operation>, <Mode>, <Ecosystem>, <DryRun>, <Dangerous>, <Install>) ->
//!   Type<()>`: the `Update` verb: Plan, apply or inspect the dependency update
//!   of the tree.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Plan, apply or inspect the dependency update of the tree.
pub fn Fn(
	Operation:Option<crate::Update::Contract::Verb::Enum>,

	Mode:Option<crate::Policy::Mode::Enum>,

	Ecosystem:Option<crate::Manifest::Kind::Enum>,

	DryRun:bool,

	Dangerous:bool,

	Install:bool,
) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let mut Resolved = crate::Policy::Defaults::Fn();

	match Mode {
		Some(Chosen) => Resolved.Mode = Chosen,

		None => {},
	}

	match Dangerous {
		true => Resolved.Dangerous.Dependents = true,

		false => {},
	}

	let Operation = M!(Take_Some_Or(
		Operation,
		Chosen,
		crate::Update::Contract::Verb::Enum::Apply
	));

	crate::Update::Execution::Run::Fn(
		&LandRoot, &Resolved, Operation, Ecosystem, DryRun, Install,
	)
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
