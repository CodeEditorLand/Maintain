//! # CodegenSync::Sync::Registry::SkyChannel::Constants::Template: the compiled `SkyChannels.ts` template
//!
//! ## Contract
//!
//! - `Const`: compiled `SkyChannels.ts` template (Rest, build time).

/// Compiled `SkyChannels.ts` template (Rest, build time).
pub const Const: &str = Compile::Template!("Source/Sync/SkyChannels.ts");
