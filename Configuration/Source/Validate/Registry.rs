//! # Validate::Registry: the static validator view over the one registry
//!
//! ## Contract
//!
//! - `Checker`: one named validator entry `{ Name, Run }`, where `Run` is a
//!   pure function of the shared `Options::Struct` returning a
//!   `Report::Report`.
//! - `All`: the validators in execution order, projected from
//!   `crate::Registry::Validators::Fn()`; the registry row owns name,
//!   description and runner. The tool-owned wrappers below stay here as typed
//!   adapters.
//! - `Find`: look one validator up by its `--Only` name.
//! - `MUST NOT` run a validator or read files at registry construction; `All`
//!   only returns function pointers (mechanism: plain `fn` items).
//! - `MUST` be the only place a validator is reached from, so the CLI, the
//!   aggregated run and the tests all see the same list (mechanism: `Run`, the
//!   gate harness and the integration test all call `All`).
//!
//! ## Limits
//!
//! - External entries (`Tools::*::Check`) are wired in
//!   `Registry::Validators::Fn` through the wrappers below; a missing module is
//!   not referenced.
//! - Order is fixed by `Registry::Validators::Fn()`, not configurable; `--Only`
//!   filters without reordering.

/// One named static validator.
#[derive(Debug, Clone, Copy)]
pub struct Checker {
	/// Validator name as spelled in `--Only`.
	pub Name: &'static str,

	/// The validator entry point.
	pub Run: fn(&Options::ValidateModelOptionsRow) -> Report::Report,
}

/// Every registered validator in execution order, projected from the registry.
pub fn All() -> Vec<Checker> {
	crate::Registry::Validators::Fn()
		.iter()
		.map(|Each| Checker { Name: Each.Name, Run: Each.Run })
		.collect()
}

/// `::ServiceGraph::Check::Run` maps every finding (error → Error,
/// warning → Warning, a pass row when there are no errors) and never
/// suppresses the real stale-fact `di-unresolved-registration` error.
pub(crate) fn Service_Graph(
	Options: &Options::ValidateModelOptionsRow,
) -> Report::Report {
	::ServiceGraph::Check::Run(&Options.Root_Path())
}

pub(crate) fn Tool_Tauri_Surface(
	Options: &Options::ValidateModelOptionsRow,
) -> Report::Report {
	crate::Tools::TauriSurface::Validation::Check::Fn(&Options.Root_Path())
}

pub(crate) fn Tool_Tauri_Scripts(
	Options: &Options::ValidateModelOptionsRow,
) -> Report::Report {
	::ToolsCore::TauriScripts::Check(&Options.Root_Path())
}

pub(crate) fn Tool_Tauri_Global_API(
	Options: &Options::ValidateModelOptionsRow,
) -> Report::Report {
	::ToolsCore::TauriGlobalAPI::Check(&Options.Root_Path())
}

pub(crate) fn Tool_Tauri_Patch_Boundary(
	Options: &Options::ValidateModelOptionsRow,
) -> Report::Report {
	crate::Tools::TauriPatchBoundary::Check(&Options.Root_Path())
}

pub(crate) fn Tool_Build_Configuration(
	Options: &Options::ValidateModelOptionsRow,
) -> Report::Report {
	::ToolsCore::BuildConfig::Check(&Options.Root_Path())
}

pub(crate) fn Tool_NLS(
	Options: &Options::ValidateModelOptionsRow,
) -> Report::Report {
	::ToolsCore::NLS::Check(&Options.Root_Path())
}

pub(crate) fn Tool_Coverage_Matrix(
	Options: &Options::ValidateModelOptionsRow,
) -> Report::Report {
	::ToolsCore::CoverageMatrix::Check(&Options.Root_Path())
}

/// Look one validator up by its `--Only` name.
pub fn Find(Name: &str) -> Option<Checker> {
	All().into_iter().find(|Each| Each.Name == Name)
}

use ::ValidateModel::{Options, Report};
