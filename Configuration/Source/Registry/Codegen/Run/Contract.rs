//! # Registry::Codegen::Run::Contract: dispatch the Contract codegen verb
//!
//! ## Contract
//!
//! - `Fn(Root, DryRun)`: calls the generator crate entry point for the
//!   `Contract` verb and returns whether any artefact changed.
//!
//! ## Limits
//!
//! - Dispatch only; the generator crate owns its work.

/// Run one codegen verb and return whether any artefact changed.
pub(crate) fn Fn(Root: &Path, DryRun: bool) -> ErrorResultType<bool> {
	::CodegenEngine::Engine::Contract::Fn::Fn(Root, DryRun)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
