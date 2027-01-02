//! # Grammar: Maintain's own proc macros
//!
//! ## Contract
//!
//! - `Closed_Forms!(Class("name" => "help", ...), ...) -> TokenStream`: expand
//!   `Action`, `Form`, `FORMS`, per-class `FORMS_<CLASS>` consts, `Classify`,
//!   `Has` and `Help`.
//! - `Template!(Model: <Path>, Render: <Path>) -> TokenStream`: scan every
//!   Element's `Source/Template.rs` (falling back to legacy `Template.rs`)
//!   relative to the calling crate's parent directory and emit `pub mod
//!   <Element>`, `Names`, `Emoji`, `Render` and `include_str!` watches.
//! - `ModuleTree!(Module?: <Ident>, Directory: "<dir>", Family?: "<prefix>",
//!   Surfaces?: "<file>") -> TokenStream`: scan `Directory` relative to the
//!   calling crate's manifest and emit the inline module tree with one
//!   `#[path]` leaf per `.rs` file, so no hand-authored module list is needed.
//!   When `Surfaces` names a Maintain-generated surface table, every
//!   implemented file's surface id must appear in its rows (compact
//!   `STRINGS`/columns or legacy `Surface: "..."` rows; filtered by `Family`);
//!   a method tile `<Family>/<Shape>/$<method>` is covered by its
//!   `<Family>/<Shape>` shape row. A missing row is a compile error. Emits
//!   `Implemented` and `Missing` surface lists plus `include_str!` watches for
//!   every scanned file and the data table. Rows are deduplicated by Surface,
//!   so a table that repeats `SURFACES` rows in its `NATIVE` handler table
//!   yields one row per distinct Surface.
//! - `MUST` prefer `Template.rs` over `Source/Template.rs` when both exist
//!   (mechanism: `if Legacy.is_file()`).
//! - `MUST` emit a compile error naming the file for a missing/unreadable
//!   template or an invalid Rust file (mechanism:
//!   `syn::Error::to_compile_error`).
//! - Refuses a malformed `Closed_Forms!` declaration or a malformed `Template!`
//!   declaration (mechanism: `syn::parse` error converted to a compile error).
//!
//! ## Limits
//!
//! - Maintain-local macros only; nothing is shared through a separate
//!   proc-macro crate.
//! - `Template!` does not write files; it only expands code at compile time.
//! - Does not guarantee a rebuild when a new Element directory appears unless
//!   an existing `include_str!` watch changes.
//! - `ModuleTree!` derives only the module tree from the Source files; a tree
//!   whose children carry `cfg`/`macro_use` attributes stays hand-authored. New
//!   files need the build script's directory watch to trigger a rebuild.
//!
//! Crate root: `Grammar` declares the proc-macro entry points (`Closed_Forms`,
//! `Template` and `ModuleTree`) and the category routers; each expansion and
//! parse helper lives in a leaf module.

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

pub(crate) mod Closed;

pub(crate) mod Template;

pub(crate) mod Tree;

/// Declare the closed Console command grammar: `Action`, `Form`, `FORMS`,
/// per-class `FORMS_<CLASS>` consts, `Classify`, `Has` and `Help`.
///
/// A declaration is `Class("name" => "help", ...)`. A malformed declaration
/// produces a compile error (mechanism: `syn::parse` error converted with
/// `to_compile_error`).
#[proc_macro]
pub fn Closed_Forms(Input: TokenStream) -> TokenStream {
	crate::Closed::Expand::Fn(Input)
}

/// Collect every Element's exported template into one compile-time registry.
///
/// The calling crate names its model type and its one renderer:
///
/// ```ignore
/// Grammar::Template! {
///     Model: ::TemplateCore::Model::TemplateCoreModelRow,
///     Render: ::TemplateCore::Render::Fn,
/// }
/// ```
///
/// The macro scans `../<Element>/Source/Template.rs` relative to the calling
/// crate's manifest directory (the `Element/` directory), falling back to the
/// legacy `../<Element>/Template.rs` while Elements migrate, parses each file
/// with `syn::parse_file` and emits `pub mod <Element> { ... }`, `Names`,
/// `Emoji(Name)` and `Render(Name, Model)`. Each file's bytes are also pulled
/// in with `include_str!`, so Cargo rebuilds when an Element edits its
/// template.
///
/// A malformed declaration, a missing or unreadable template file, or a file
/// that is not valid Rust produces a compile error naming the file
/// (mechanism: `syn::Error::to_compile_error`).
#[proc_macro]
pub fn Template(Input: TokenStream) -> TokenStream {
	crate::Template::Expand::Fn(Input)
}

/// Derive a module tree from the Source files under `Directory`, checked
/// against the surface table when `Surfaces` is given.
///
/// ```ignore
/// Grammar::ModuleTree! {
///     Module: VSCodeAPI,
///     Directory: "Configuration/Source/VSCodeAPI",
///     Family: "VSCodeAPI",
///     Surfaces: "Configuration/Generated/Transport/SurfaceDescriptor.rs",
/// }
/// ```
///
/// Every `.rs` file becomes a `#[path]` leaf inside inline directory modules;
/// a file whose surface id is absent from `Surfaces` (filtered to `Family`,
/// with a `<Family>/<Shape>/$<method>` tile covered by its shape row) produces
/// a compile error. The expansion also carries `Implemented` and `Missing`
/// surface lists and `include_str!` watches for every scanned file and the
/// data table.
#[proc_macro]
pub fn ModuleTree(Input: TokenStream) -> TokenStream {
	crate::Tree::Emit::Entry::Fn(Input)
}

use proc_macro::TokenStream;
