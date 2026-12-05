
//! # Eliminate::Result: the alias every inlining pass returns
//!
//! ## What this is
//!
//! `Type<T>` is `std::result::Result<T, Eliminate::Error::Enum>`.
//!
//! ## Why it exists
//!
//! The transform's signatures then name one error type and one spelling, so
//! a reader meets `Type<Option<String>>` and knows which failure it matches
//! without following the enum.
//!
//! ## What it refuses
//!
//! - A second error parameter: the enum is fixed by the path.
//! - `anyhow`: the enum is the contract.

/// The result every inlining pass returns.
pub type Type<T> = std::result::Result<T, super::Error::Enum>;
