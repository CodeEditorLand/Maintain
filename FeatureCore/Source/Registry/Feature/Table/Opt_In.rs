//! # FeatureCore::Registry::Feature::Table::Opt_In: the authored Opt-in non-reactor features feature rows
//!
//! ## Contract
//!
//! - Each leaf exports one `Const: FeatureRow` authored row; `Table::List::Const`
//!   concatenates every category in authored order.
//!
//! ## Limits
//!
//! - Data only; no behavior lives here.

pub mod Debug;

pub mod DebugREPL;

pub mod ResearchPreview;

pub mod PluginFS;

pub mod MistDNS;

pub mod MistWebSocket;

pub mod TauriProfileACL;

pub mod TauriUpdater;

pub mod trace;

pub mod Telemetry;

pub mod Test;
