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
	Operation:crate::Codegen::Engine::Verb::Enum,

	DryRun:bool,

	Check:bool,
) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	// `--Check` is read-only: it verifies facts and refuses stale ones with the
	// regeneration instruction. A plain generator run refreshes stale facts
	// through the existing Rest generator first.
	match Check {
		true => {
			crate::Facts::Ensure::Check(&LandRoot)
				.map_err(::Generator::Runtime::Error::Enum::Refused)?;
		},

		false => {
			crate::Facts::Ensure::Auto(&LandRoot)
				.map_err(::Generator::Runtime::Error::Enum::Refused)?;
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

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Root;
