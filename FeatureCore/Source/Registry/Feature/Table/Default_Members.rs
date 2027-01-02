//! # FeatureCore::Registry::Feature::Table::Default_Members: the authored Default members feature rows
//!
//! ## Contract
//!
//! - Each leaf exports one `Const: FeatureRow` authored row; `Table::List::Const`
//!   concatenates every category in authored order.
//!
//! ## Limits
//!
//! - Data only; no behavior lives here.

pub mod ExtensionHostCocoon;

pub mod AirIntegration;

pub mod terminals;

pub mod Surface_Generated;

pub mod Surface_Override;
