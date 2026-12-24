//! # Oracle::Support: shared text, language and span helpers
//!
//! ## Contract
//!
//! - `LanguageOf::Fn`, `LanguageName::Fn`, `PatternName::Fn`, `Slice::Fn`,
//!   `LineOf::Fn` and `Hash::Fn`: the extension-to-source-type mapping, the
//!   language name, the binding-pattern name, the span text, the one-based line
//!   and the SHA-256 digest.
//!
//! ## Limits
//!
//! - One category router of `Oracle`; each leaf owns one function.

pub mod Hash;

pub mod LanguageName;

pub mod LanguageOf;

pub mod LineOf;

pub mod PatternName;

pub mod Slice;
