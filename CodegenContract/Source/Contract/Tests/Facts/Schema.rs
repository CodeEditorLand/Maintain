//! # Contract::Tests::Facts::Schema: schema validity and rejection tests
//!
//! ## Contract
//!
//! - `Is_Valid_And_Counted` proves the authored schema is non-empty, valid,
//!   uniquely named and digest-stable;
//!   `Rejects_Non_CamelCase_And_Alias_Collision` proves malformed wire names
//!   and alias collisions are reported.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Is_Valid_And_Counted;

pub mod Rejects_Non_CamelCase_And_Alias_Collision;
