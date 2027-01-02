//! # Boundary: the Maintain plane boundary gate
//!
//! ## Contract
//!
//! - `Contract::Plane::Const`: `"Maintenance"` - Maintain is the
//!   maintenance/control plane, not a Product Element, Research/Driver, Probe,
//!   Parity agent or Water/Route owner.
//! - `Contract::Owner::Const`: `"Maintain"` - one owner for maintenance acts.
//! - `Contract::ForbiddenTokens::Const`: research/driver/Water artifacts
//!   Maintain must never reference (`Keys.json`, `Research/`,
//!   `Classification.json`, `RouteState.json`, `Coverage.json`, `Parity.json`,
//!   `Replay.json`, `Unobservable.json`, `Water Emit`). Product `Keys.rs`
//!   modules and the generated `Fact/Keys.rs` table are product-owned.
//! - `Contract::ForbiddenDeps::Const`: crates Maintain must never depend on
//!   (`Water`, `Schema`, `Policy`, `Extension`, `Harness`, `Oracle`, `Shock`,
//!   `Coverage`, `Parity`, `Reverse`, `Flow`, `Addon`, `Script`, `Keys`,
//!   `Research`, `Driver`); the active leaf crates `Compile` and `Oracle` are
//!   allowed.
//! - `Scan::Scan_Text::Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered
//!   hits of a forbidden token in code lines; `//` comments are not facts and
//!   tokens match only as whole file-name tokens.
//! - `Manifest::Deps_Of::Fn(Manifest) -> Vec<String>`: forbidden dependency
//!   names declared under `[dependencies]`, `[build-dependencies]` or
//!   `[dev-dependencies]`.
//! - `Manifest::Package_Deps_Of::Fn(Manifest) -> Vec<String>`: forbidden
//!   package names declared under `dependencies`, `devDependencies`,
//!   `peerDependencies` or `optionalDependencies` in a `package.json` manifest.
//! - `Contract::ElementForbiddenFiles::Const`: research/driver/Water artifact
//!   files no Element may keep under its own tree (`Keys.json`,
//!   `Classification.json`, ledgers and generated contracts); product `Keys.rs`
//!   modules are allowed.
//! - `Report::Fn(LandRoot) -> Result<Summary::ReportSummaryRow, String>`: scans
//!   Maintain's `Configuration/Source` and every Maintain leaf crate source
//!   (`Boundary/Source`, `Codegen*/Source`, `Compile/Source`,
//!   `TelemetryStack/Source`, `DecisionPolicy/Source`, `Derive*/Source`,
//!   `FeatureCore/Source`, `Facts/Source`, `Fixture/Source`, `Format/Source`,
//!   `Generator/Source`, `GeneratorRegistry/Source`, `Grammar/Source`,
//!   `Icon/Source`, `Implementation/Source`, `Intake/Configuration/Source`,
//!   `Knowledge/Source`, `KnowledgeCore/Source`, `Manifest/Source`,
//!   `Manual/Source`, `PerformanceCore/Source`,
//!   `PerformanceDocumentation/Source`, `TemplateCore/Source`,
//!   `ToolsCore/Source`, `ConfigurationCore/Source`, `Census/Source`,
//!   `CLIEliminate/Source`, `MaintainDeclaration/Source`,
//!   `DocumentationCore/Source`, `RunFallback/Source`, `RunVariable/Source`,
//!   `RunArgument/Source`, `RunSwitch/Source`, `BuildVariable/Source`,
//!   `BuildFallback/Source`, `BuildTarget/Source`, `BuildEnvironment/Source`,
//!   `BuildManifest/Source`, `BuildError/Source`, `BuildArgument/Source`,
//!   `RunError/Source`, `RunRender/Source`, `RunWorkbench/Source`,
//!   `RunMerge/Source`, `RunProfileModel/Source`, `RunResolve/Source`,
//!   `RunLog/Source`, `RunWatcher/Source`, `RunConfig/Source`,
//!   `RunProfile/Source`, `LanguageAssociations/Source`, `AssetTables/Source`,
//!   `ContributionGraph/Source`, `VerificationMatrix/Source`,
//!   `FeatureMatrix/Source`, `WorkspaceTopology/Source`, `Mine/Source`,
//!   `Oracle/Source`, `Plan/Source`, `Query/Source`, `Receipt/Source`,
//!   `Reconcile/Source`, `Release/Source`, `Repository/Source`,
//!   `Resolve/Source`, `Runtime/Source`, `Scenario/Source`, `Serve/Source`,
//!   `ServiceGraph/Source`, `StateAuthority/Source`, `Transfer/Source`,
//!   `ValidateModel/Source`, `Verify/Source`, `Viewer/Source`, `Watch/Source`),
//!   `Override`/`Generated` when present, and `Cargo.toml`; skips Maintain's
//!   own `Boundary` rule files and checks forbidden references, files,
//!   dependencies and cross-plane `pub use` facades.
//! - `Report::Summary::Passed`: no forbidden references, files, dependencies or
//!   cross-plane facades.
//! - `Elements::Fn(LandRoot) ->
//!   Result<Vec<ElementSummary::ElementsElementSummary>, String>`: audits every
//!   workspace Element for its README plane/owner declaration, forbidden
//!   references, files, `Cargo.toml` dependencies, `package.json` dependencies
//!   and cross-plane `pub use` facades; forbidden token hits honor the shared
//!   `Common::Boundary::Rule::TokenAllowed` exception owner, each Element's own
//!   `Boundary` rule files are skipped, and Element directories excluded by the
//!   root `Cargo.toml` `[workspace] exclude` list are skipped.
//! - `Scan::Facades_Of::Fn(Text) -> Vec<(usize, String)>`: cross-plane `pub
//!   use` facade lines, delegated to `Common::Boundary::Scan::Facades_Of::Fn`.
//! - `Test_Path::Fn(Relative) -> bool` and `Test_Path::File_Name(Name) -> bool`:
//!   the one canonical test-path and test-file-name predicate for Maintain
//!   validators and the `Elements` walk, owning the plural `Tests/` directory
//!   exclusion and the test/declaration file names.
//! - Facade classification and legitimate cross-crate re-exports share one
//!   owner: `Common::Boundary::Rule::{FacadeRoot, FacadeRoots,
//!   FacadeExceptions, FacadeAllowed}`. Only a leading `::` or a root in
//!   `FacadeRoots::Const` is a facade; local barrel re-exports are allowed; an
//!   allowlisted `(file, root)` pair in `FacadeExceptions::Const` is skipped
//!   using the root-relative `/`-separated path.
//! - `Check::Check_Elements::Fn(LandRoot) -> Result<String, String>`: hard
//!   cross-Element gate over `Elements`.
//! - `Check::Fn(LandRoot) -> Result<String, String>`: hard gate.
//! - `MUST NOT` read a Water/Route ledger or Research/Keys artifact to decide:
//!   the gate is a static boundary check over Maintain itself.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - Skips `Target`, `node_modules` and `.git` while walking.
//! - Does not validate Maintain's behaviour; it proves only that Maintain stays
//!   on the maintenance/control side of the boundary.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
pub mod Lexeme;

pub mod Check;

pub mod Contract;

pub mod Elements;

pub mod Manifest;

pub mod Report;

pub mod Scan;

pub mod Test_Path;
