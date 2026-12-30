//! # DeriveChannel::Stub::Extract: the channel stub table read as data
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<Vec<Row::Struct>, Vec<String>>`:
//!   parses the Rust source and returns the `(Channel, Methods)` rows of the
//!   top-level `Table` constant, in declaration order; an empty table yields an
//!   empty vector, which is the burn-down goal.
//! - `MUST` read the rows from the constant's initialiser, never from a regex
//!   over the file text (mechanism: `syn::parse_file` and a typed
//!   `syn::Expr::Array` walk).
//! - Refuses a source that does not parse, a missing `Table` constant, a
//!   non-string field and a row that does not have two fields with
//!   `Err(Vec<String>)` prefixed with `Path` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads only a top-level `const Table` whose initialiser is an array (or a
//!   reference to one) of two-element string tuples.
//! - Does not validate the `Methods` text as JSON; the consumer hydrator owns
//!   that.
//!
//! Cohesive mechanism: `Fn` and `Rows` are one extraction pass over the
//! constant initialiser.

#[path = "Extract/Fn.rs"]
pub mod Fn;

#[path = "Extract/Rows.rs"]
pub mod Rows;
