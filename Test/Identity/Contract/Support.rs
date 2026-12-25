//! # Test::Identity::Contract::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Case`, `Complete`, `Contract`, `Key`, `Record`,
//!   `Recorded`, `Text`, `Vector`, `Vectors`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Case.rs"]
pub mod Case;

#[path = "Support/Complete.rs"]
pub mod Complete;

#[path = "Support/Contract.rs"]
pub mod Contract;

#[path = "Support/Key.rs"]
pub mod Key;

#[path = "Support/Record.rs"]
pub mod Record;

#[path = "Support/Recorded.rs"]
pub mod Recorded;

#[path = "Support/Text.rs"]
pub mod Text;

#[path = "Support/Vector.rs"]
pub mod Vector;

#[path = "Support/Vectors.rs"]
pub mod Vectors;
