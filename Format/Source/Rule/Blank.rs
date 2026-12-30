//! # Format::Rule::Blank: the blank-line rule for one file
//!
//! ## Contract
//!
//! - Re-exports the shared depth primitives from `Style::Blank` so the Rust
//!   scanner and the TypeScript scanner here read one rule.
//! - `Rust` and `TypeScript` own only the file wrapper: extension check,
//!   generated-file fence, read, transform and write-if-changed.
//!
//! ## Limits
//!
//! - Decides no boundary itself; `Style::Blank` owns the rule and both
//!   scanners.
//!
//! Because: `dum Format` and the emitters must insert the same blank lines, so
//! the rule lives in `Style` and this module only applies it to a path.

pub mod Rust;

pub mod TypeScript;

pub use Style::Blank::{Chain, Closing, Insert, Scan, State, Step};
