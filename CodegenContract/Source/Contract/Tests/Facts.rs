//! # Contract::Tests::Facts: schema validation and drift-pin tests
//!
//! ## Contract
//!
//! - `Schema` proves the authored schema is valid, uniquely named and
//!   digest-stable and rejects non-camelCase wire names and alias collisions;
//!   `Pins` proves the pin checkers pass matching sources and fail drift.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Pins;

pub mod Schema;
