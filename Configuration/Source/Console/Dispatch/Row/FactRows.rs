//! # Console::Dispatch::Row::FactRows: FactRows category router
//!
//! ## Contract
//!
//! - Declares the `FactRows` children of `Console::Dispatch::Row`:
//!   `Factkinds`, `Mined`, `Candidates`, `Candidate`, `Tools`, `Tool`; each
//!   is read from `Row/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Factkinds.rs"]
pub mod Factkinds;

#[path = "Mined.rs"]
pub mod Mined;

#[path = "Candidates.rs"]
pub mod Candidates;

#[path = "Candidate.rs"]
pub mod Candidate;

#[path = "Tools.rs"]
pub mod Tools;

#[path = "Tool.rs"]
pub mod Tool;
