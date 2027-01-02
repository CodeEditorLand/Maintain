//! # FeatureCore::Registry::Capability: capability rows and lookups
//!
//! ## Contract
//!
//! - `Table::Const`: every declared tier capability, once.
//! - `Capabilities::Fn`: the capability table accessor and single-owner capability contract.
//! - `Find::Fn`: capability lookup by tier name.
//!
//! ## Limits
//!
//! - Pure data and lookups; `FeatureCore::Validate` owns capability invariant decisions.
//!
//! Schema index: this file declares its children and holds no definition of its own.

pub mod Capabilities;

pub mod Find;

pub mod Table;
