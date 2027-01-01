//! # CLI::Run::Operations::Script: Run one environment or release script over the tree.
//!
//! ## Contract
//!
//! - `Fn(<Operation>, <Action>, <Name>, <Event>, <Property>, <DryRun>) ->
//!   Type<()>`: the `Script` verb: Run one environment or release script over
//!   the tree.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run one environment or release script over the tree.
pub fn Fn(
	Operation:crate::Script::Contract::Verb::ContractVerbEnumType,

	Action:Option<crate::Script::Contract::Action::ContractActionEnum>,

	Name:Option<String>,

	Event:Option<String>,

	Property:Vec<String>,

	DryRun:bool,
) -> ErrorResultType<()> {

	let LandRoot = Root::Fn::Fn()?;

	crate::Script::Command::Run::Fn(
		&LandRoot,

		Operation,

		Action,

		Name.as_deref(),

		Event.as_deref(),

		&Property,

		DryRun,
	)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Root;
