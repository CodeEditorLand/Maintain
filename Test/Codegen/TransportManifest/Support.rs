//! # Test::Codegen::TransportManifest::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ChannelServer`, `Coverage`, `DescriptorRows`,
//!   `Handlers`, `Measurement`, `Model`, `Read`, `Protocol`, `Reverse`, `Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/ChannelServer.rs"]
pub mod ChannelServer;

#[path = "Support/Coverage.rs"]
pub mod Coverage;

#[path = "Support/DescriptorRows.rs"]
pub mod DescriptorRows;

#[path = "Support/Handlers.rs"]
pub mod Handlers;

#[path = "Support/Measurement.rs"]
pub mod Measurement;

#[path = "Support/Model.rs"]
pub mod Model;

#[path = "Support/Read.rs"]
pub mod Read;

#[path = "Support/Reverse.rs"]
pub mod Reverse;

#[path = "Support/Root.rs"]
pub mod Root;

#[path = "Support/Protocol.rs"]
pub mod Protocol;
