//! # CodegenSync::Sync::Registry::Stub::Constants::TemplateSource: the authored `ChannelStubMap.ts` template tracker
//!
//! ## Contract
//!
//! - `Const`: tracks the TypeScript template so cargo rebuilds when it changes.

/// Tracks the TypeScript template so cargo rebuilds when it changes.
pub const Const:&str = include_str!("../../../ChannelStubMap.ts");
