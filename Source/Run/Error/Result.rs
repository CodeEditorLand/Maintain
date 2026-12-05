
//! # Run::Error::Result: the alias every fallible run step returns
//!
//! ## What this is
//!
//! `Type<T>` is `std::result::Result<T, Run::Error::Enum>`.
//!
//! ## Why it exists
//!
//! A step's signature then names one error type and one spelling, so a
//! caller reads `Type<()>` and knows which failure it will match.
//!
//! ## What it refuses
//!
//! - A second error parameter: the enum is fixed by the path.
//! - A rendered cause: the enum carries the error.

/// The result every fallible run step returns.
pub type Type<T> = std::result::Result<T, super::Enum>;
