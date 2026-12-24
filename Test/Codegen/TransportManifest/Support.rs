//! # Test::Codegen::TransportManifest::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ChannelServer`, `Handlers`, `Model`, `Read`, `Reverse`, `Root`, `Water`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod ChannelServer;

pub mod Handlers;

pub mod Model;

pub mod Read;

pub mod Reverse;

pub mod Root;

pub mod Water;
