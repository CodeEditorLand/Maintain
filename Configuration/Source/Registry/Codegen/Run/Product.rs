//! # Registry::Codegen::Run::Product: dispatch the Product codegen verb
//!
//! ## Contract
//!
//! - `Fn(Root, DryRun)`: calls the generator crate entry point for the
//!   `Product` verb and returns whether any artefact changed.
//!
//! ## Limits
//!
//! - Dispatch only; the generator crate owns its work.

/// Run one codegen verb and return whether any artefact changed.
pub(crate) fn Fn(Root: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Mutated = ::CodegenProduct::Product::Merge::Fn::Fn(Root, DryRun)
		.map(|Each| Each.Changed)?;

	let Projected = ::CodegenProduct::Product::RestBundle::Fn(Root, DryRun)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Manifest)?;

	Ok(Mutated || Projected)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
