//! # ToolsCore::PruneIncremental::SectionReport: one SectionReport row type and Notice wrapper
//!
//! ## Contract
//!
//! - `Struct`, `Kind`, `Type`, `Validate`, `As_Container`: one leaf each.
//!
//! ## Limits
//!
//! - Thin `pub mod` router; the parent owns the prune contract.

pub mod As_Container;

pub mod Kind;

pub mod Struct;

pub mod Type;

pub mod Validate;
