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

	// A plain run writes; `--DryRun` and `--Check` ask the generator for the
	// comparison only (`DryRun || Check`), and `--Check` fails on a difference.
	let Changed = crate::Codegen::Engine::Run::Fn(
		&Root::Fn::Fn()?,

		Operation,

		DryRun || Check,
	)?;

	if Check && Changed {
		eprintln!("codegen: the tree is not what the generator would write");

		std::process::exit(1);
	}

	Ok(())
}

use crate::Runtime::{Error::Result::Type, Root};
