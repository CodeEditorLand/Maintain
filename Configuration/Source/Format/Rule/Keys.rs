//! # Format::Rule::Keys: sort the keys of object-like literals
//!
//! ## Contract
//!
//! - `Rust(Target:&Target::Struct) -> Type<Outcome::Struct>`: sort the keys of
//!   `json!({ ... })` maps in one Rust file and return the outcome.
//! - `TypeScript(Target:&Target::Struct) -> Type<Outcome::Struct>`: sort the
//!   keys of object literals in one script file and return the outcome.
//! - `Transform_Rust(Source:&str, _Path:&Path) -> String`: the sorted Rust
//!   text, or the source unchanged when it does not parse.
//! - `MUST` delegate the TypeScript transform and the shared slot-preserving
//!   sort to `Style::Keys` so `dum Format` and the emitters agree.
//! - Refuses a path under an `Exclude::Const` directory and a file that is not UTF-8
//!   by reporting `Skipped` (mechanism: `Keep::Fn`, `from_utf8`).
//!
//! ## Limits
//!
//! - Sorts `json!` maps only, not struct literals or `serde_json::Map`
//!   construction.
//! - Does not normalise spacing or indentation; `rustfmt` and Prettier do that
//!   afterwards.
//!
//! Because: the shared sort lives in `Style`; this module owns only the Rust
//! AST walk and the file boundary.

pub mod Rust;

pub mod TypeScript;

mod Apply;

pub mod Transform;

mod Collector;

mod Rust_Comments;

mod Exclude;

mod Keep;

pub use Style::Keys::Collect::Transform_TypeScript::Fn as Transform_TypeScript;

pub use Style::Keys::Rule::Is_Script::Fn as Is_Script;

pub use Style::Keys::Rule::Own_Line::Fn as Own_Line;
