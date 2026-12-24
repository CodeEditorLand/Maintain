//! # Gate::Check::Contract::RoundTrip: RoundTrip category router
//!
//! ## Contract
//!
//! - Declares the `RoundTrip` children of `Gate::Check::Contract`:
//!   `Cfg_Check_Lines`, `Assembly_Round_Trip`, `Connective_Round_Trip`,
//!   `Cell_Round_Trip`, `Activation_Round_Trip`, `Build_Round_Trip`,
//!   `Report_Words`; each is read from `Contract/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Cfg_Check_Lines.rs"]
pub(in crate::Gate) mod Cfg_Check_Lines;

#[path = "Assembly_Round_Trip.rs"]
pub(in crate::Gate) mod Assembly_Round_Trip;

#[path = "Connective_Round_Trip.rs"]
pub(in crate::Gate) mod Connective_Round_Trip;

#[path = "Cell_Round_Trip.rs"]
pub(in crate::Gate) mod Cell_Round_Trip;

#[path = "Activation_Round_Trip.rs"]
pub(in crate::Gate) mod Activation_Round_Trip;

#[path = "Build_Round_Trip.rs"]
pub(in crate::Gate) mod Build_Round_Trip;

#[path = "Report_Words.rs"]
pub(in crate::Gate) mod Report_Words;
