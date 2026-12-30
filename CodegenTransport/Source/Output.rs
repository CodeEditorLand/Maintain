//! # CodegenTransport::Output: the transport manifest and mirrors
//!
//! ## Contract
//!
//! - `Schema index`: declares the output child `Transport`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Output` declares the transport generator module.

pub mod Transport;
