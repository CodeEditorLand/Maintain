//! # Template::Registry: every Element's exported template, collected at build
//!
//! ## Contract
//!
//! - `Grammar::Template! { Model, Render }`: scans
//!   `../<Element>/Source/Template.rs` relative to this crate (falling back to
//!   the legacy `../<Element>/Template.rs` while Elements migrate), parses each
//!   file and emits `pub mod <Element>`, `Names`, `Emoji(<Name>)` and
//!   `Render(<Name>, <Model>) -> Result<String, String>`.
//! - `MUST` treat the `Element/` directory as the list, never a hand-kept list
//!   of Elements (mechanism: macro directory scan).
//! - Refuses a template the model does not fit: the generated `Render` call
//!   fails to compile against the template's signature (mechanism: type check).
//! - `MUST` pull every template file in with `include_str!` so Cargo rebuilds
//!   when one changes (mechanism: generated `include_str!`).
//!
//! ## Limits
//!
//! - Does not validate a template's content beyond Rust parsing and the model
//!   type check.
//! - `Render` returns `Err` for a name no Element exports a template for.
//! - When an Element has both `Template.rs` and `Source/Template.rs`, the
//!   legacy card wins.

Grammar::Template! {

	Model: ::TemplateCore::Model::TemplateCoreModelRow,

	Render: ::TemplateCore::Render::Fn,
}
