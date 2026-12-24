//! # Codegen::Sync::Vocabulary::Define::Constants::Template: the compiled `Defines.ts` template
//!
//! ## Contract
//!
//! - `Const`: compiled `Defines.ts` template (Rest, build time).

/// Compiled `Defines.ts` template (Rest, build time).
pub const Const:&str =
	Compile::Template!("Configuration/Source/Codegen/Sync/Defines.ts");
