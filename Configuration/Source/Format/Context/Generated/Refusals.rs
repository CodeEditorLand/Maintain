//! # Format::Context::Generated::Refusals: The two spellings of the refusal a generated file carries.
//!
//! ## Contract
//!
//! - `Const`: The two spellings of the refusal a generated file carries.
//!
//! ## Limits
//!
//! - One leaf of `Format::Context::Generated`; the parent module owns the shared contract.

/// The two spellings of the refusal a generated file carries.
///
/// `do not edit` is what both generators here write; `do not modify` is the
/// same instruction from a tool that is not in this tree, and a stamp that
/// says it is as much a refusal as the other.
pub const Const:[&str; 2] = ["do not edit", "do not modify"];
