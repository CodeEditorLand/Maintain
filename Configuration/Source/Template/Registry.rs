//! # Template::Registry: every Element's exported template, collected at build
//!
//! ## What this is
//!
//! One macro invocation. `MaintainMacro::Template!` scans
//! `../<Element>/Source/Template.rs` relative to this crate (legacy
//! `../<Element>/Template.rs` while Elements migrate), parses each file and
//! emits `pub mod <Element>` plus `Names`, `Emoji(Name)` and `Render(Name,
//! Model)`.
//!
//! ## Why it exists
//!
//! Each Element owns the shape of its own entry; Maintain owns the collection
//! and the layout. A compile-time scan means an Element's template is Rust
//! checked against the model, and adding an Element is one file - never a line
//! added to a list here.
//!
//! ## What it refuses
//!
//! - A hand list of Elements: the scan reads the directory.
//! - A template the model does not fit: the generated `Render` call fails to
//!   compile against the template's signature.
//! - A stale build: every template file is pulled in with `include_str!`, so
//!   Cargo rebuilds when one changes.

MaintainMacro::Template! {

	Model: crate::Template::Model::Struct,

	Render: crate::Template::Render::Fn,
}
