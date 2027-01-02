//! # FeatureCore::Registry::Feature::Table::Rest: the authored Rest crate feature rows
//!
//! ## Contract
//!
//! - Each leaf exports one `Const: FeatureRow` authored row; `Table::List::Const`
//!   concatenates every category in authored order.
//!
//! ## Limits
//!
//! - Data only; no behavior lives here.

pub mod RestReactorBuild;

pub mod TestStage;

pub mod Console;

pub mod FactScanCacheTest;
