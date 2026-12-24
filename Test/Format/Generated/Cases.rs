//! # Test::Format::Generated::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ClaimsAStampPastTheFirst512Bytes`, `SkipsAStampAndKeepsItsNeighbour`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/ClaimsAStampPastTheFirst512Bytes.rs"]
pub mod ClaimsAStampPastTheFirst512Bytes;

#[path = "Cases/SkipsAStampAndKeepsItsNeighbour.rs"]
pub mod SkipsAStampAndKeepsItsNeighbour;
