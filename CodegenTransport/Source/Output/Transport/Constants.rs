//! # CodegenTransport::Output::Transport::Constants: the Transport manifest path and producer constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Header`, `Producer` and `RustTarget`; owns no
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the Transport constants.

pub mod Header;

pub mod Producer;

pub mod RustTarget;
