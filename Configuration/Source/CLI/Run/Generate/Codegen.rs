//! # CLI::Run::Generate::Codegen: Run one code generator over the tree.
//!
//! ## Contract
//!
//! - `Fn(<Operation>, <DryRun>, <Check>) -> Type<()>`: the `Codegen` verb: Run
//!   one code generator over the tree.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run one code generator over the tree.
pub fn Fn(
	Operation: crate::Registry::Codegen::Table::VerbTable::Enum,

	DryRun: bool,

	Check: bool,
) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	// `--Check` is read-only: it verifies facts and refuses stale ones with the
	// regeneration instruction. A plain generator run refreshes stale facts
	// through the existing Rest generator first.
	match Check {
		true => {
			::Facts::Ensure::Check(&LandRoot).map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
			)?;
		},

		false => {
			::Facts::Ensure::Auto(&LandRoot).map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
			)?;
		},
	}

	// A plain run writes; `--DryRun` and `--Check` ask the generator for the
	// comparison only (`DryRun || Check`), and `--Check` fails on a difference.
	let Changed =
		crate::Codegen::Engine::Run::Fn(&LandRoot, Operation, DryRun || Check)?;

	if Check && Changed {
		eprintln!("codegen: the tree is not what the generator would write");

		std::process::exit(1);
	}

	if !DryRun && !Check {
		let Store_Path =
			LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

		Store::Knowledge::Carrier::Project::Fn(&Store_Path).map_err(|Why| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
				"knowledge-carrier: project: {Why}"
			))
		})?;
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
