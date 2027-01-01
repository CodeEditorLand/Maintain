//! # Derive::Define::Extract: the build-time define table read as data
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<Vec<Row::ProjectRowRow>,
//!   Vec<String>>`: parses the Rust source and returns the `(Define, Env,
//!   Default, Kind)` rows of the top-level `Table` constant, in declaration
//!   order.
//! - `MUST` read the rows from the constant's initialiser, never from a regex
//!   over the file text (mechanism: `syn::parse_file` and a typed
//!   `syn::Expr::Array` walk).
//! - Refuses a source that does not parse, a missing `Table` constant, a
//!   non-string field and a row that does not have four fields with
//!   `Err(Vec<String>)` prefixed with `Path` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads only a top-level `const Table` whose initialiser is an array (or a
//!   reference to one) of four-element string tuples.
//! - Does not evaluate any other constant expression; a row built from a named
//!   constant is refused rather than guessed.
//!
//! Cohesive mechanism: `Fn`, `Rows` and `Str` are one extraction pass over the
//! constant initialiser.

#[path = "Extract/Fn.rs"]
pub mod Fn;

#[path = "Extract/Rows.rs"]
pub mod Rows;
