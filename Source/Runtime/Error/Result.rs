//! # Runtime::Error::Result: the alias every fallible verb returns
//!
//! ## What this is
//!
//! `Type<T>` is `std::result::Result<T, Runtime::Error::Enum>`.
//!
//! ## Why it exists
//!
//! A verb's signature then names one error type and one spelling, so a
//! caller reads `Type<()>` and knows which failure it will match.
//!
//! ## What it refuses
//!
//! - A second error parameter: the enum is fixed by the path.
//! - `anyhow`: the enum is the contract.

/// The result every maintenance verb returns.
pub type Type<T> = std::result::Result<T, super::Enum>;
