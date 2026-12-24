//! # Codegen::Sync::Registry::Route::Constants::TemplateSource: the authored `ChannelRouteMap.ts` template tracker
//!
//! ## Contract
//!
//! - `Const`: tracks the TypeScript template so cargo rebuilds when it changes.

/// Tracks the TypeScript template so cargo rebuilds when it changes.
pub const Const:&str = include_str!("../../../ChannelRouteMap.ts");
