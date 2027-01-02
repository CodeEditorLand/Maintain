//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Exception: one Exception row type and Container wrapper
//!
//! ## Contract
//!
//! - `As_Container`, `Kind`, `Struct`, `Type`, `Validate`: one leaf each.
//!
//! ## Limits
//!
//! - Thin `pub mod` router; the parent owns the inference contract.

pub mod As_Container;

pub mod Kind;

pub mod Struct;

pub mod Type;

pub mod Validate;

