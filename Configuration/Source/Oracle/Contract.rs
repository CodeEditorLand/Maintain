//! # Oracle::Contract: the report schema name and observation status
//!
//! ## Contract
//!
//! - `Schema::Const`: the report's schema name, bumped when a consumer must
//!   change.
//! - `Observed::Const`: what the report observed, and how far it got.
//!
//! ## Limits
//!
//! - One category router of `Oracle`; each leaf owns one constant.

pub mod Observed;

pub mod Schema;
