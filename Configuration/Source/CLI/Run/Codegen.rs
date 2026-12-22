//! # CLI::Run::Codegen: Run one code generator over the tree.
//!
//! ## Contract
//!
//! - `Fn(<Operation>, <DryRun>, <Check>) -> Type<()>`: the `Codegen` verb: Run
//!   one code generator over the tree.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::{Error::Result::Type, Root};

/// Run one code generator over the tree.
pub fn Fn(
	Operation:crate::Codegen::Verb::Enum,

	DryRun:bool,

	Check:bool,
) -> Type<()> {
	let Drift =
		crate::Codegen::Run::Fn(&Root::Fn()?, Operation, DryRun || Check)?;

	if Check && Drift {
		eprintln!("codegen: the tree is not what the generator would write");

		std::process::exit(1);
	}

	Ok(())
}
