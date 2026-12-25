//! # Gate::Check::State::DTO: DTO category router
//!
//! ## Contract
//!
//! - Declares the `DTO` children of `Gate::Check::State`: `DTO_Parity`; each is
//!   read from `State/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "DTO_Parity.rs"]
pub mod DTO_Parity;
