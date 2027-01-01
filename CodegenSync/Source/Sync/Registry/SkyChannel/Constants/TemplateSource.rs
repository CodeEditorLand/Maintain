//! # CodegenSync::Sync::Registry::SkyChannel::Constants::TemplateSource: the authored `SkyChannels.ts` template tracker
//!
//! ## Contract
//!
//! - `Const`: tracks the TypeScript template so cargo rebuilds when it changes.

/// Tracks the TypeScript template so cargo rebuilds when it changes.
pub const Const: &str = include_str!("../../../SkyChannels.ts");
