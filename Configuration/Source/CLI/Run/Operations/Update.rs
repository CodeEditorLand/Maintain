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
	Operation: Option<crate::Update::Contract::Verb::ContractVerbEnumType>,

	Mode: Option<crate::Policy::Mode::PolicyModeEnum>,

	Ecosystem: Option<::Manifest::Kind::ManifestKindEnum>,

	DryRun: bool,

	Dangerous: bool,

	Install: bool,
) -> ErrorResultType<()> {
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
		crate::Update::Contract::Verb::ContractVerbEnumType::Apply
	));

	crate::Update::Execution::Run::Fn(
		&LandRoot, &Resolved, Operation, Ecosystem, DryRun, Install,
	)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
