//! # FeatureCore::Registry::Feature::Table::Route_Gates: the authored Route gates (composer-selected) feature rows
//!
//! ## Contract
//!
//! - Each leaf exports one `Const: FeatureRow` authored row; `Table::List::Const`
//!   concatenates every category in authored order.
//!
//! ## Limits
//!
//! - Data only; no behavior lives here.

pub mod RouteServer;

pub mod RouteWindow;

pub mod RouteEmbedded;

pub mod RouteIPC;

pub mod RouteCocoon;

pub mod DevLog;
