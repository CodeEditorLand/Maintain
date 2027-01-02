//! # Gate::Check::Surface: Surface category router
//!
//! ## Contract
//!
//! - Declares the `Surface` categories `Checks` (the public effect-claims,
//!   track-model and services-parity checks), `Internal` (the restricted
//!   generated-source, gate-file, codegen, factory-local and Knowledge DCE
//!   checks); each category router declares its children from `Surface/<Child>.rs`.
//! - `Checks`: public category router; callers use
//!   `Gate::Check::Surface::Checks::<Child>`.
//! - `Internal`: restricted `pub(in crate::Gate)` category router; callers
//!   inside `crate::Gate` use `Gate::Check::Surface::Internal::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.
//! - No re-export facade: every caller uses the path-qualified leaf module.

pub mod Checks;

pub(in crate::Gate) mod Internal;
