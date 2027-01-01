//! # Intake::Contract: the protocol identity, limits and result alias
//!
//! ## Contract
//!
//! - `Schema::Const`, `Limit::Const`, `ArtifactLimit::Const`,
//!   `RequireLimit::Const`, `Tracked::Const` and `Result::ContractResultType`:
//!   the exchange protocol constants and the refusal result alias.
//!
//! ## Limits
//!
//! - One category router of `Intake`; each leaf owns one constant or alias.

pub mod ArtifactLimit;

pub mod Limit;

pub mod RequireLimit;

pub mod Result;

pub mod Schema;

pub mod Tracked;
