//! # Derive::Editor::Lower::Contract::Number: A literal's type is not fixed until its context is known.
//!
//! ## Contract
//!
//! - `Const`: A literal's type is not fixed until its context is known.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Contract`; the parent module owns the
//!   shared contract.

/// A literal's type is not fixed until its context is known.
pub(crate) const Const:&str = "Number";
