//! # FeatureCore::Registry::Feature::Table::Maintain: the authored Maintain crate feature rows
//!
//! ## Contract
//!
//! - Each leaf exports one `Const: FeatureRow` authored row; `Table::List::Const`
//!   concatenates every category in authored order.
//!
//! ## Limits
//!
//! - Data only; no behavior lives here.

pub mod Reactor;

pub mod TestStage;

pub mod Query;
