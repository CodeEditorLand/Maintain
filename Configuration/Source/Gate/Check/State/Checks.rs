//! # Gate::Check::State::Checks: Checks category router
//!
//! ## Contract
//!
//! - Declares the `Checks` children of `Gate::Check::State`: `Store_Digest`,
//!   `Error_Declarations`, `Cfg_Round_Trip`, `Provider_Qualified`,
//!   `Report_Message`, `Factory_Manifest`, `Connective_Fold`; each is read
//!   from `State/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Store_Digest.rs"]
pub(in crate::Gate) mod Store_Digest;

#[path = "Error_Declarations.rs"]
pub(in crate::Gate) mod Error_Declarations;

#[path = "Cfg_Round_Trip.rs"]
pub(in crate::Gate) mod Cfg_Round_Trip;

#[path = "Provider_Qualified.rs"]
pub(in crate::Gate) mod Provider_Qualified;

#[path = "Report_Message.rs"]
pub(in crate::Gate) mod Report_Message;

#[path = "Factory_Manifest.rs"]
pub(in crate::Gate) mod Factory_Manifest;

#[path = "Connective_Fold.rs"]
pub(in crate::Gate) mod Connective_Fold;
