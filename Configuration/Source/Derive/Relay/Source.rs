//! # Derive::Relay::Source: the relay source tables
//!
//! ## Contract
//!
//! - `Schema index`: declares `Channel`, `Claims`, `MainContext`, `Routes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Source/Channel.rs"]
pub mod Channel;

#[path = "Source/Claims.rs"]
pub mod Claims;

#[path = "Source/MainContext.rs"]
pub mod MainContext;

#[path = "Source/Routes.rs"]
pub mod Routes;
