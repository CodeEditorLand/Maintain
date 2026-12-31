//! # Intake::Contract::Result: the refusal result alias
//!
//! ## Contract
//!
//! - `Type<T>`: a result whose failure is a refusal reason, not an error chain.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Contract`; the parent module owns the shared
//!   contract.

/// A result whose failure is a refusal reason, not an error chain.
pub type ContractResultType<T> = std::result::Result<T, String>;
