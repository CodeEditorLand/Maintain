//! # FeatureCore::Registry::Manifest: owning Cargo manifest paths and reads
//!
//! ## Contract
//!
//! - `Owners::Const`: owning crate to authored Cargo manifest path.
//! - `Read::Fn(Root)`: read every owning crate's authored `[features]` names.
//!
//! ## Limits
//!
//! - Used only to check registry/manifest parity; manifests stay authored.
//!
//! Schema index: this file declares its children and holds no definition of its own.

pub mod Owners;

pub mod Read;
