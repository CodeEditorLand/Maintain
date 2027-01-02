//! # Gate::Check::State: State category router
//!
//! ## Contract
//!
//! - Declares the `State` categories `DTO` (the public DTO parity gate),
//!   `Pulse` (watch spans and rings), `Checks` (digests, declarations, cfg,
//!   providers, reports, manifests and connective folds); each category router
//!   declares its children from `State/<Child>.rs`.
//! - `DTO`: public category router; callers use
//!   `Gate::Check::State::DTO::<Child>`.
//! - `Pulse` and `Checks`: restricted `pub(in crate::Gate)` category routers;
//!   callers inside `crate::Gate` use `Gate::Check::State::Pulse::<Child>` and
//!   `Gate::Check::State::Checks::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.
//! - No re-export facade: every caller uses the path-qualified leaf module.

pub mod DTO;

pub(in crate::Gate) mod Pulse;

pub(in crate::Gate) mod Checks;
