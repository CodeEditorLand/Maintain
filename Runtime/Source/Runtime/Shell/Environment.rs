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

#[path = "Environment/Augment.rs"]
pub mod Augment;

#[path = "Environment/Join.rs"]
pub mod Join;

#[path = "Environment/Path.rs"]
pub mod Path;

#[path = "Environment/Path_Value.rs"]
pub mod Path_Value;

#[path = "Environment/Push.rs"]
pub mod Push;
