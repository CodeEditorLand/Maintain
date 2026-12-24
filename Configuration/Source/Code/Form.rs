//! # Code::Form: the code-mode forms
//!
//! ## Contract
//!
//! - `Feature::Fn`, `When::Fn`, `Resolve_Flag::Fn`, `Land::Fn`, `Walk::Fn` and
//!   `Identifiers::Fn`: the feature proposal, rail-flag resolution and walk
//!   forms.
//!
//! ## Limits
//!
//! - One category router of `Code`; each leaf owns one function.

pub mod Feature;

pub mod Identifiers;

pub mod Land;

pub mod Resolve_Flag;

pub mod Walk;

pub mod When;
