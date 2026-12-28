//! # Format::Rule::Keys::Collector: The Rust AST walk: `json!` brace groups and struct literals.
//!
//! ## Contract
//!
//! - `Struct`: The Rust AST walk: `json!` brace groups and struct literals.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Keys`; the parent module owns the shared
//!   contract.

pub mod Visit;

pub mod Scan_Tokens;

pub mod Scan_Object;

/// The Rust AST walk: `json!` brace groups and struct literals.
pub struct Struct<'a> {

	pub(super) Source:&'a str,

	pub(super) Containers:Vec<Container::Struct>,
}

use Style::Keys::{Collect::Literal_Key, Container, Entry};
