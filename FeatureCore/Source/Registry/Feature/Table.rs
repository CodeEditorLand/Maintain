//! # FeatureCore::Registry::Feature::Table: every declared feature row, once
//!
//! ## Contract
//!
//! - `List::Const`: every feature declared once, with its owner, domain, strategy,
//!   policy and implementation. Strategy defaults to `UpstreamTypeScriptShim`;
//!   Rust-native strategies are used only at host boundaries, performance paths
//!   and build/control planes.
//!
//! ## Limits
//!
//! - Thin router: `List::Const` is the one assembly leaf and each category router
//!   declares one-export `Const: FeatureRow` leaves; no `pub use`.
//!
//! ## Hierarchy
//!
//! - Categories: `Unified_Core`, `Route_Gates`, `Default_Members`, `Opt_In`,
//!   `Reactor_Slices`, `Rest`, `Maintain`, `Air` (authored section order).

pub mod Unified_Core;

pub mod Route_Gates;

pub mod Default_Members;

pub mod Opt_In;

pub mod Reactor_Slices;

pub mod Rest;

pub mod Maintain;

pub mod Air;

pub mod List;
