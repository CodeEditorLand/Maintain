//! # Build::Driver::Derive: derive and store every generated mirror before a build
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<()>`: run `Codegen::Engine::All::Fn::Fn` with
//!   writes enabled, print one `derived` line per generator that changed, and
//!   return the first failure.
//! - `MUST` derive every mirror from the tree's own declarations before the
//!   build consumes it, so no mirror is hand-edited or hand-synced (mechanism:
//!   the one `Codegen::Engine::All::Fn::Fn` call).
//! - `MUST` be idempotent: a second run over an unchanged tree changes nothing
//!   (mechanism: every generator compares bytes before writing).
//! - `MUST NOT` run on a dry run; the caller gates it (mechanism: no flag; the
//!   caller decides).
//!
//! ## Limits
//!
//! - Does not cover the Water-emitted Rust trees or Rest's generated facts;
//!   those producers emit during their own runs.
//! - Does not gate the result; `Gate::Check::Surface::Codegen_Check::Fn`
//!   compares with `DryRun`.
//!
//! Because: the build system is the only producer of the mirrors, so a clean
//! checkout builds without a human or an agent running a generator first.

/// Derive and store every generated mirror the build consumes.
///
/// # Errors
///
/// Returns the first generator's failure, naming the operation.
pub fn Fn(LandRoot:&Path) -> Type<()> {
	// Every mirror below is derived from the tree; the Rest fact snapshot it
	// reads must be current first (auto-regenerated when stale). `Auto_Gated`
	// is `Auto` unless the opt-in `Reactor` feature + `LAND_REACTOR_FACTS`
	// route the ensure through `Facts::Proactor::Ensure_Sync`.
	crate::Facts::Ensure::Auto_Gated(LandRoot)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	let Changed = crate::Codegen::Engine::All::Fn::Fn(LandRoot, false)?;

	for Name in Changed {
		println!("derived\t{}\tchanged", Name);
	}

	Ok(())
}

use std::path::Path;

use crate::Runtime::Error::Result::Type;
