//! # LibraryMaintain::Test::Boundary: the Maintain plane boundary test
//!
//! ## Contract
//!
//! - `Boundary::Check::Fn` passes on the Maintain tree with no forbidden
//!   references, files, dependencies or cross-plane `pub use` facades; the
//!   active leaf crate `Compile` is allowed and research dependencies stay
//!   refused.
//! - `Boundary::Scan::Scan_Text::Fn` reports a forbidden token in a code line,
//!   matches only whole file-name tokens (`EnvKeys.rs` is not `Keys.rs`) and
//!   ignores one in a `//` comment.
//! - `Boundary::Report::Fn` scans Maintain's `Configuration/Source` and all
//!   seventeen leaf crate sources (`Codegen`, `Compile`, `Derive`,
//!   `FeatureCore`, `Format`, `Generator`, `Grammar`, `Icon`, `Implementation`,
//!   `Intake`, `Knowledge`, `Oracle`, `Query`, `Release`, `Repository`,
//!   `Runtime`, `Scenario`), skips Maintain's own `Boundary` rule files, and
//!   allows product `Keys.rs` modules while refusing research artifacts.
//! - `Compile_Graph_Leaf_Crates_Stay_Below_Maintain` proves every leaf crate is
//!   a root workspace member with a Maintain dependency, no leaf depends on
//!   Maintain, the leaf graph is acyclic, heavy dependencies live in their leaf
//!   owners, and Implementation no longer depends on Codegen.
//! - `Workspace_Dependency_Hygiene` proves no member repeats a
//!   workspace-enabled feature, no external `[workspace.dependencies]` entry is
//!   unreferenced, and every Prettier plugin and plugin devDependency agree
//!   between `prettier.config.js` and the root `package.json`, and every
//!   Element tsconfig `compilerOptions.types` package is declared and no
//!   `ts-node` config lacks a `ts-node` dependency, with synthetic negative
//!   controls for each rule.
//! - `Boundary::Manifest::Deps_Of::Fn` and
//!   `Boundary::Manifest::Package_Deps_Of::Fn` report only forbidden Cargo and
//!   npm dependencies.
//! - `Boundary::Elements::Fn` audits every workspace Element for its README
//!   declaration, forbidden references, files, `Cargo.toml`/`package.json`
//!   dependencies and cross-plane `pub use` facades; forbidden token hits honor
//!   the shared `Common::Boundary::Rule::TokenAllowed` exceptions and each
//!   Element's own `Boundary` rule files are skipped.
//! - Synthetic Element trees prove the file-presence, package dependency and
//!   cross-plane facade checks refuse violations while barrel re-exports and
//!   allowlisted cross-crate re-exports are allowed; product `Keys.rs` modules
//!   and policy names are allowed while research `Keys.json` references and
//!   files stay refused; canonical linked-owner README declarations are
//!   accepted.
//! - The 16 workspace Elements are audited by `Boundary::Elements::Fn`; the
//!   listed Elements share boundary coverage and workspace-excluded research
//!   assets are skipped while real Elements stay audited.
//! - `Verification_Debt_Notes_Are_Recorded` reads the Wind and Maintain READMEs
//!   and requires each to keep its `Verification debt:` note.
//!
//! ## Limits
//!
//! - Proves the boundary on the current checkout; it does not enumerate every
//!   possible forbidden artifact.
//! - Nothing at this level: a failing boundary or missed token fails the test.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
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

#[path = "Boundary/Boundary.rs"]
pub mod Boundary;

#[path = "Boundary/Manifest.rs"]
pub mod Manifest;

#[path = "Boundary/Scan.rs"]
pub mod Scan;

#[path = "Boundary/Support.rs"]
pub mod Support;
