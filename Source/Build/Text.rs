
//! # Build::Text: the two product-name transforms
//!
//! ## What this is
//!
//! `Pascal` turns a delimiter-separated word into PascalCase; `Words` turns
//! a PascalCase name back into its lowercase words.
//!
//! ## Why it exists
//!
//! The generated product name is PascalCase joined by underscores, and the
//! generated bundle identifier is lowercase words joined by dots. Both are
//! derived from the same inputs, so the two directions must agree or a
//! product and its identifier would name different things.
//!
//! ## What it refuses
//!
//! - A second split rule: `Pascal` and `Words` are the only transforms.
//! - A locale-dependent case: ASCII casing is the contract.
//! - An empty segment: consecutive delimiters are dropped.
//!
//! Schema index: `Text` declares the two name transforms.

pub mod Pascal;
pub mod Words;
