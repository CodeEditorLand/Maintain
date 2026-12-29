//! # Codegen::Sync::Registry::Route::Constants::Template: the compiled `ChannelRouteMap.ts` template
//!
//! ## Contract
//!
//! - `Const`: compiled `ChannelRouteMap.ts` template (Rest, build time).

/// Compiled `ChannelRouteMap.ts` template (Rest, build time).
pub const Const:&str =
	Compile::Template!("Configuration/Source/Codegen/Sync/ChannelRouteMap.ts");
