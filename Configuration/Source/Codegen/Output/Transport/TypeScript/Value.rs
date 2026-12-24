//! # Codegen::Output::Transport::TypeScript::Value: the typed values of one transport manifest row
//!
//! ## Contract
//!
//! - `Schema index`: declares `Cancellation`, `Handler`, `Names`, `Proxy` and
//!   `Shape`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Value` declares the Transport TypeScript value helpers.

pub mod Cancellation;

pub mod Handler;

pub mod Names;

pub mod Proxy;

pub mod Shape;
