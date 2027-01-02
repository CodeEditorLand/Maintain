//! # Test::Validate::Support::Fixture: scratch root and fixture-writing helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Scratch`, `Write_Fixture`,
//!   `Write_Lifecycle_Fixture`, `Write_Profile_Icon_Art`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Fixture/Scratch.rs"]
pub mod Scratch;

#[path = "Fixture/Write_Fixture.rs"]
pub mod Write_Fixture;

#[path = "Fixture/Write_Lifecycle_Fixture.rs"]
pub mod Write_Lifecycle_Fixture;

#[path = "Fixture/Write_Profile_Icon_Art.rs"]
pub mod Write_Profile_Icon_Art;
