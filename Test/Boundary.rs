//! # LibraryMaintain::Test::Boundary: the Maintain plane boundary test
//!
//! ## Contract
//!
//! - `Boundary::Check::Fn` passes on the Maintain tree with no forbidden
//!   references, files, dependencies or `pub use` facades.
//! - `Boundary::Scan::Scan_Text::Fn` reports a forbidden token in a code line
//!   and ignores one in a `//` comment.
//! - `Boundary::Manifest::Deps_Of::Fn` and
//!   `Boundary::Manifest::Package_Deps_Of::Fn` report only forbidden Cargo and
//!   npm dependencies.
//! - `Boundary::Elements::Fn` audits every Element for its README declaration,
//!   forbidden references, files, `Cargo.toml`/`package.json` dependencies,
//!   `pub use` facades and typed `Store::Derived::Kind::WaterEmitState` emit
//!   state; `Boundary::Check::Fn::Check_Elements::Fn` passes on the current
//!   tree.
//! - Synthetic Element trees prove the file-presence, package dependency,
//!   facade and emit-state checks refuse violations.
//! - `Mountain_Manifest_Is_Audited_Under_Owner_Named_Tree`: Mountain's
//!   typed emit state is read from `Configuration/Generated/Water`; emit-state
//!   rows for the bare `Configuration/Generated` root are not Mountain's.
//! - The 13 Elements listed below are pinned by the shared
//!   `Boundary::Elements::Fn` audit.
//! - `Verification_Debt_Notes_Are_Recorded` reads the Water, Wind and Maintain
//!   READMEs and requires each to keep its `Verification debt:` note.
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
