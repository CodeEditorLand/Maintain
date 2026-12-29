//! # Runtime::Shell::Environment: the PATH a child script needs
//!
//! ## Contract
//!
//! - `Path::Fn(Prefixes:&[PathBuf]) -> String`: the `PATH` value for a child:
//!   `Prefixes` first, then the resolved shell's directory when absent, then
//!   the inherited `PATH`, joined with `std::env::join_paths` (never a literal
//!   separator).
//! - `Path_Value::Fn(Base:&str, Prefixes:&[PathBuf]) -> String`: the same over
//!   an explicit base `PATH` value.
//! - `MUST NOT` use a literal `:` or `;` to join or split `PATH` (mechanism:
//!   `std::env::join_paths` and `std::env::split_paths`).
//!
//! ## Limits
//!
//! - A `PATH` value `join_paths` cannot represent falls back to the base value
//!   unchanged.
//!
//! Schema index: `Environment` declares its five leaves.

pub mod Augment;

pub mod Join;

pub mod Path;

pub mod Path_Value;

pub mod Push;
