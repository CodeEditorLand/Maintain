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
pub const Const:[Kind::FormatKindEnum; 6] = [
	Kind::FormatKindEnum::Dos2Unix,

	Kind::FormatKindEnum::Shell,

	Kind::FormatKindEnum::Markdown,

	Kind::FormatKindEnum::Prettier,

	Kind::FormatKindEnum::Python,

	Kind::FormatKindEnum::Rust,
];

use crate::Kind;
