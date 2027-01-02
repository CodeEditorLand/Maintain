//! # Format::Integrity::Check: parser-backed checks for Rust and TypeScript/JavaScript
//!
//! ## Contract
//!
//! - `Rust::Fn` parses Rust through `syn::parse_file` and refuses structural
//!   damage; `TypeScript::Fn` parses TypeScript/JavaScript through the one
//!   shared OXC boundary and refuses structural damage.
//! - Both return the label plus the parser error or the suspicious tail error.
//!
//! ## Limits
//!
//! - Parse only; no type checking or semantic proof.

pub mod Rust;

pub mod TypeScript;
