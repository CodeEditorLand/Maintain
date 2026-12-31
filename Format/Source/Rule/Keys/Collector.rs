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
pub struct KeysCollector<'a> {
	pub(super) Source:&'a str,

	pub(super) Containers:Vec<Style::Keys::Object_Literal::KeysObject_Literal>,
}

use Style::Keys::Object_Literal::KeysObject_Literal;
