//! # CodegenSync::Sync::Registry::ChannelEvent::Constants::TemplateSource: the authored `ChannelEvent.ts` template tracker
//!
//! ## Contract
//!
//! - `Const`: tracks the TypeScript template so cargo rebuilds when it changes.

/// Tracks the TypeScript template so cargo rebuilds when it changes.
pub const Const: &str = include_str!("../../../ChannelEvent.ts");
