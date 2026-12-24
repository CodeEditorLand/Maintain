//! # Template::Index: the Element index layout
//!
//! ## Contract
//!
//! - `Fn::Fn(<Cards>) -> Result<String, String>`: renders the `Index/Heading.md`
//!   heading followed by a Markdown table with `Columns::Const` cards per row,
//!   padded with empty cells, in the order the cards arrive, then resolves it
//!   through `Template::Render::Fn`.
//! - `MUST` read the heading source from `Index/Heading.md` through
//!   `include_str!`; this module only lays out rows and cells (mechanism:
//!   `include_str!` + `view!`).
//! - `MUST` keep every row exactly `Columns::Const` cells wide; the last row is
//!   padded with empty cells (mechanism: fill loop).
//! - Refuses a card that is not already rendered text: cells arrive as
//!   `(String, String)` and are inserted verbatim (mechanism: type and
//!   `Unescaped`).
//!
//! ## Limits
//!
//! - Does not sort or order the cards; the caller's arrival order is kept.
//! - Does not write the index; `Run::Fn` owns the save.
//! - Does not validate the Markdown or the cell content.
//!
//! Schema index: `Index` declares its three leaves.

pub mod Columns;

pub mod Fn;

pub mod Heading;
