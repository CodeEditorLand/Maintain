//! # CodegenSync::Sync::Registry::Stub::Constants::Template: the compiled `ChannelStubMap.ts` template
//!
//! ## Contract
//!
//! - `Const`: compiled `ChannelStubMap.ts` template (Rest, build time).

/// Compiled `ChannelStubMap.ts` template (Rest, build time).
pub const Const:&str = Compile::Template!("Source/Sync/ChannelStubMap.ts");
