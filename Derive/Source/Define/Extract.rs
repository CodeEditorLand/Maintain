//! # Derive::Define::Extract: the build-time define table read as data
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str, Root:&Path) -> Result<Vec<Row::ProjectRowRow>,
//!   Vec<String>>`: parses the Rust source and returns the `(Define, Env,
//!   Default, Kind)` rows of the top-level `Table` constant, in declaration
//!   order. A field may be a string literal or a named constant (`Const` or a
//!   `crate::...` constant path resolved through out-of-line module files under
//!   `Root`).
//! - `MUST` read the rows from the constant's initialiser and resolve named
//!   constants syntactically, never from a regex over the file text (mechanism:
//!   `syn::parse_file`, a typed `syn::Expr::Array` walk and `Resolve::Fn`).
//! - Refuses a source that does not parse, a missing `Const` constant, a
//!   non-string field, an unresolved named constant and a row that does not
//!   have four fields with `Err(Vec<String>)` prefixed with `Path` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Reads only a top-level `const Const` whose initialiser is an array (or a
//!   reference to one) of four-element tuples whose fields are string literals
//!   or resolvable named string constants.
//! - Does not evaluate macros, concatenations, inline modules, `use` aliases or
//!   re-export aliases; an unresolved named constant is refused rather than
//!   guessed.
//!
//! Cohesive mechanism: `Fn`, `Rows`, `Resolve` and `Str` are one extraction pass
//! over the constant initialiser and its named constants.

#[path = "Extract/Fn.rs"]
pub mod Fn;

#[path = "Extract/Resolve.rs"]
pub mod Resolve;

#[path = "Extract/Rows.rs"]
pub mod Rows;
