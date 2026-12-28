//! # Validate::Registry: the one table of static validators
//!
//! ## Contract
//!
//! - `Checker`: one named validator entry `{ Name, Run }`, where `Run` is a
//!   pure function of the shared `Options::Struct` returning a
//!   `Report::Report`.
//! - `All`: the validators in execution order: `profiles`, `golden`, `defines`,
//!   `tauri-config`, `dto-contracts`, `runtime-ts`, `fact-keys`,
//!   `knowledge-dce`, `shared-framework`, `bundle-dce`, followed by any
//!   registered external checks (the Tauri tooling surface, when present).
//! - `Find`: look one validator up by its `--Only` name.
//! - `MUST NOT` run a validator or read files at registry construction; `All`
//!   only returns function pointers (mechanism: plain `fn` items).
//! - `MUST` be the only place a new validator is added, so the CLI, the
//!   aggregated run and the tests all see the same list (mechanism: `Run` and
//!   the integration test both call `All`).
//!
//! ## Limits
//!
//! - External entries (`Tools::*::Check`) are wired here once their modules
//!   land; a missing module is not referenced, so this crate never depends on
//!   an unlanded sibling migration.
//! - Order is fixed, not configurable; `--Only` filters without reordering.

use crate::Validate::{Options, Report};

/// One named static validator.
#[derive(Debug, Clone, Copy)]
pub struct Checker {
	/// Validator name as spelled in `--Only`.
	pub Name:&'static str,

	/// The validator entry point.
	pub Run:fn(&Options::Struct) -> Report::Report,
}

/// Every registered validator in execution order.
pub fn All() -> Vec<Checker> {
	vec![
		Checker { Name:"profiles", Run:crate::Validate::Check::Profiles::Run },
		Checker { Name:"golden", Run:crate::Validate::Check::Golden::Run },
		Checker { Name:"defines", Run:crate::Validate::Check::Defines::Run },
		Checker {
			Name:"tauri-config",

			Run:crate::Validate::Check::Tauri_Config::Run,
		},
		Checker {
			Name:"dto-contracts",

			Run:crate::Validate::Check::DTO_Contracts::Run,
		},
		Checker {
			Name:"runtime-ts",

			Run:crate::Validate::Check::Runtime_Ts::Run,
		},
		Checker {
			Name:"fact-keys",

			Run:crate::Validate::Check::Fact_Derived_Keys::Run,
		},
		Checker { Name:"facts", Run:crate::Validate::Check::Facts::Run },
		Checker {
			Name:"knowledge-dce",

			Run:crate::Validate::Check::Knowledge_DCE_Parity::Run,
		},
		Checker {
			Name:"shared-framework",

			Run:crate::Validate::Check::Shared_Framework::Run,
		},
		Checker {
			Name:"bundle-dce",

			Run:crate::Validate::Check::Bundle_DCE::Run,
		},
		Checker {
			Name:"derivations",

			Run:crate::Validate::Check::Derivations::Run,
		},
		Checker {
			Name:"provenance",

			Run:crate::Validate::Check::Provenance::Run,
		},
		Checker { Name:"tauri-surface", Run:Tool_Tauri_Surface },
		Checker { Name:"tauri-scripts", Run:Tool_Tauri_Scripts },
		Checker { Name:"tauri-global-api", Run:Tool_Tauri_Global_API },
		Checker { Name:"tauri-patch-boundary", Run:Tool_Tauri_Patch_Boundary },
		Checker { Name:"build-config", Run:Tool_Build_Config },
		Checker { Name:"nls", Run:Tool_NLS },
		Checker { Name:"coverage-matrix", Run:Tool_Coverage_Matrix },
		Checker { Name:"service-graph", Run:Service_Graph },
		Checker {
			Name:"oxc-facade",

			Run:crate::Validate::Check::Oxc_Facade::Run,
		},
		Checker {
			Name:"acronym-naming",

			Run:crate::Validate::Check::Acronym_Naming::Run,
		},
		Checker {
			Name:"dependency-graph",

			Run:crate::Validate::Check::Dependency_Graph::Run,
		},
		Checker {
			Name:"test-applicability",

			Run:crate::Validate::Check::Test_Applicability::Run,
		},
		Checker {
			Name:"inventory-drift",

			Run:crate::Validate::Check::Inventory_Drift::Run,
		},
		Checker {
			Name:"generator-scripts",

			Run:crate::Validate::Check::Generator_Scripts::Run,
		},
		Checker {
			Name:"json-boundary",

			Run:crate::Validate::Check::JSON_Boundary::Run,
		},
	]
}

/// `crate::ServiceGraph::Check::Run` maps every finding (error → Error,
/// warning → Warning, a pass row when there are no errors) and never
/// suppresses the real stale-fact `di-unresolved-registration` error.
fn Service_Graph(Options:&Options::Struct) -> Report::Report {
	crate::ServiceGraph::Check::Run(&Options.Root_Path())
}

fn Tool_Tauri_Surface(Options:&Options::Struct) -> Report::Report {
	crate::Tools::TauriSurface::Check(&Options.Root_Path())
}

fn Tool_Tauri_Scripts(Options:&Options::Struct) -> Report::Report {
	crate::Tools::TauriScripts::Check(&Options.Root_Path())
}

fn Tool_Tauri_Global_API(Options:&Options::Struct) -> Report::Report {
	crate::Tools::TauriGlobalAPI::Check(&Options.Root_Path())
}

fn Tool_Tauri_Patch_Boundary(Options:&Options::Struct) -> Report::Report {
	crate::Tools::TauriPatchBoundary::Check(&Options.Root_Path())
}

fn Tool_Build_Config(Options:&Options::Struct) -> Report::Report {
	crate::Tools::BuildConfig::Check(&Options.Root_Path())
}

fn Tool_NLS(Options:&Options::Struct) -> Report::Report {
	crate::Tools::NLS::Check(&Options.Root_Path())
}

fn Tool_Coverage_Matrix(Options:&Options::Struct) -> Report::Report {
	crate::Tools::CoverageMatrix::Check(&Options.Root_Path())
}

/// Look one validator up by its `--Only` name.
pub fn Find(Name:&str) -> Option<Checker> {
	All().into_iter().find(|Each| Each.Name == Name)
}
