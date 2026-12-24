//! # Run::Setup::Profile: the run profiles
//!
//! ## Contract
//!
//! - `Schema index:` declares the run-profile surface: `Alias` (alias lookup),
//!   `Config` (run settings), `Default` (default profile name), `Entry` (one
//!   profile), `Environment` (profile from the environment), `Load` (profile
//!   loader), `Merge` (profile merge), `Settings` (settings or defaults) and
//!   `Validate` (warnings and issues).
//! - `MUST NOT` define profile logic at this level; each child owns its own
//!   contract (mechanism: this file contains only module declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.
//!
//! Schema index: `Profile` declares the run-profile surface.

pub mod Apply;

pub mod Model;

pub mod Resolve;
