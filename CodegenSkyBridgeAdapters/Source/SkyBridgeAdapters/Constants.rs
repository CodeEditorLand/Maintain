//! # CodegenSkyBridgeAdapters::SkyBridgeAdapters::Constants: authored path, schema and producer constants
//!
//! ## Contract
//!
//! - One `pub const Const` leaf per authored constant: `Facts`, `Protocol`,
//!   `Policy`, `Directory`, `Producer`, `Schema`, `Policy_Schema`.
//!
//! ## Limits
//!
//! - Thin `pub mod` router; consumers read `Constants::<Name>::Const`.

pub mod Facts;

pub mod Protocol;

pub mod Policy;

pub mod Directory;

pub mod Producer;

pub mod Schema;

pub mod Policy_Schema;
