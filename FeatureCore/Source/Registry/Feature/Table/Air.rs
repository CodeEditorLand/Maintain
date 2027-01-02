//! # FeatureCore::Registry::Feature::Table::Air: the authored Air crate feature rows
//!
//! ## Contract
//!
//! - Each leaf exports one `Const: FeatureRow` authored row; `Table::List::Const`
//!   concatenates every category in authored order.
//!
//! ## Limits
//!
//! - Data only; no behavior lives here.

pub mod ReactorIndexing;

pub mod MistDNS;

pub mod appimage;

pub mod deb;

pub mod rpm;
