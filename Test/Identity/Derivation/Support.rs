//! # Test::Identity::Derivation::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Address`, `Case`, `Cases`, `Complete`, `Record`,
//!   `Vector`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Address.rs"]
pub mod Address;

#[path = "Support/Case.rs"]
pub mod Case;

#[path = "Support/Cases.rs"]
pub mod Cases;

#[path = "Support/Complete.rs"]
pub mod Complete;

#[path = "Support/Record.rs"]
pub mod Record;

#[path = "Support/Vector.rs"]
pub mod Vector;
