//! # ToolsCore::NLS::Projection::OutputFile: one OutputFile row type and Container wrapper
//!
//! ## Contract
//!
//! - `Struct`, `Kind`, `Type`, `Validate`, `As_Container`: one leaf each.
//!
//! ## Limits
//!
//! - Thin `pub mod` router; the parent owns the projection contract.

pub mod As_Container;

pub mod Kind;

pub mod Struct;

pub mod Type;

pub mod Validate;
