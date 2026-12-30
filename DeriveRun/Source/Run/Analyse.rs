//! # DeriveRun::Run::Analyse: the type closure and reachability analysis
//!
//! ## Contract
//!
//! - `Schema index`: declares `Bare`, `Closure`, `Named`, `Value_`, `Walk`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Analyse/Bare.rs"]
pub mod Bare;

#[path = "Analyse/Closure.rs"]
pub mod Closure;

#[path = "Analyse/Named.rs"]
pub mod Named;

#[path = "Analyse/Value_.rs"]
pub mod Value_;

#[path = "Analyse/Walk.rs"]
pub mod Walk;
