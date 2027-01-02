//! # Codegen::Engine::All::Fn: run every generator in dependency-safe parallel waves
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<Vec<&'static str>>`: run the
//!   dependency-safe waves of `Plan::Waves` through the bounded ordered
//!   `Runtime::Pool::Ordered::Each::Fn` executor, return the names that changed
//!   in `Registry::Codegen::Table::VerbTable::Operations::Const` order, and propagate the first failure naming its
//!   operation. Verbs in one wave are independent by declared inputs/outputs
//!   and `Target/Knowledge.redb` access (see `Plan`); waves run in order so
//!   every dependency completes before its dependents.
//! - `MUST` keep the list in one place; `Build::Driver::Derive::Fn` and
//!   `Gate::Check::Surface::Internal::Codegen_Check::Fn` both call this (mechanism: one
//!   `Registry::Codegen::Table::VerbTable::Operations::Const`).
//! - `MUST` keep the result deterministic: changed names are emitted in
//!   `Registry::Codegen::Table::VerbTable::Operations::Const` order regardless of worker completion order, and the
//!   first failure is the earliest failing wave's first failing operation in
//!   that wave's input order.
//!
//! ## Limits
//!
//! - Does not decide when to run: the build calls it before a real build, the
//!   gate calls it with `DryRun` to compare (mechanism: the flag is the
//!   caller's).
//! - Does not add a pool or worker cap; the ordered executor uses the shared
//!   Maintain worker topology (`MAINTAIN_WORKERS`, memory-aware sizing).
//! - Does not report artefact paths; each generator prints its own `Show`
//!   lines.

/// Run every generator wave and return the names that changed.
///
/// # Errors
///
/// Returns `Enum::Refused` naming the operation when one generator fails.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<Vec<&'static str>> {
	let Waves = super::Plan::Waves();

	let Results = super::Plan::Run(&Waves, |Name, Operation| {
		super::super::Run::Fn(LandRoot, Operation, DryRun).map_err(|Each| {
			RuntimeErrorEnum::Refused(format!("{Name}: {Each}"))
		})
	})?;

	let mut Changed_Flags: Vec<bool> =
		vec![false; crate::Registry::Codegen::Table::VerbTable::Operations::Const.len()];

	for (Name, Did_Change) in Results {
		if Did_Change {
			if let Some(Position) = crate::Registry::Codegen::Table::VerbTable::Operations::Const
				.iter()
				.position(|(Candidate, _)| *Candidate == Name)
			{
				Changed_Flags[Position] = true;
			}
		}
	}

	let Changed: Vec<&'static str> = crate::Registry::Codegen::Table::VerbTable::Operations::Const
		.iter()
		.enumerate()
		.filter_map(|(Position, (Name, _))| {
			Changed_Flags[Position].then_some(*Name)
		})
		.collect();

	if !DryRun {
		let Store_Path =
			LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

		Store::Knowledge::Carrier::Project::Fn(&Store_Path).map_err(|Why| {
			RuntimeErrorEnum::Refused(format!(
				"knowledge-carrier: project: {Why}"
			))
		})?;
	}

	Ok(Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
