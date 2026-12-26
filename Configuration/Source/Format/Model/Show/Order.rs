//! # Format::Model::Show::Order: The order the per-pass counts print in.
//!
//! ## Contract
//!
//! - `Const`: The order the per-pass counts print in.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Show`; the parent module owns the shared
//!   contract.

/// The order the per-pass counts print in.
pub const Const:[Kind::Enum; 6] = [
	Kind::Enum::Dos2Unix,

	Kind::Enum::Shell,

	Kind::Enum::Markdown,

	Kind::Enum::Prettier,

	Kind::Enum::Python,

	Kind::Enum::Rust,
];

use crate::Format::{Kind, Model::Report, Target};
