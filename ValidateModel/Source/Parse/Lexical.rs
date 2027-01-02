//! # ValidateModel::Parse::Lexical: length-preserving lexical helpers
//!
//! ## Contract
//!
//! - `Strip_Comments` replaces `//`, `/* */` and HTML comments with spaces,
//!   preserving byte length and newlines so offsets still map to line numbers.
//! - `Mask_Strings` blanks string/template contents while keeping quotes and
//!   newlines; `Astro_Masked` keeps only Astro frontmatter and `<script>`
//!   bodies in a same-length buffer.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

// ---------------------------------------------------------------------------
// Lexical helpers (length-preserving)
// ---------------------------------------------------------------------------

pub mod Strip_Comments;
pub mod Mask_Strings;
pub mod Astro_Masked;
