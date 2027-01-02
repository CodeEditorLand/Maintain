//! # FeatureCore::Registry::Tier::TierFeatureRow: one tier/flag to Cargo feature mapping row
//!
//! ## Contract
//!
//! - `Struct`: one row of the tier/flag to Cargo feature mapping (`Key`, `Value`, `Feature`).
//! - `Kind` / `Type`: the canonical `FeatureCoreTierFeatureRow` Container kind and row type.
//! - `Validate::Fn` validates the Key; `As_Container` wraps the row as a Container row.
//!
//! ## Limits
//!
//! - Plain data row; the barrel `Registry::Tier` declares this module.
//!
//! ## Hierarchy
//!
//! - `As_Container`: `Struct::As_Container` method.
//! - `Kind`: `Carrier::Define_Container_Kind!` output.
//! - `Struct`: the row structure.
//! - `Type`: `Carrier::Row<Kind>` alias.
//! - `Validate`: `Fn(&Struct)` validator.
//!
//! Schema index: this file declares its children.

pub mod As_Container;

pub mod Kind;

pub mod Struct;

pub mod Type;

pub mod Validate;
