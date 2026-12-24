//! # Codegen::Output::Transport::Constants::Template: the compiled `Transport.ts` skeleton
//!
//! ## Contract
//!
//! - `Const`: compiled `Transport.ts` skeleton (Rest, build time): the authored
//!   types and the empty `ENTRIES`/`CHANNELS`/`CLASSIFIED` declarations the
//!   TypeScript machine patches.

/// Compiled `Transport.ts` skeleton (Rest, build time): the authored types and
/// the empty `ENTRIES`/`CHANNELS`/`CLASSIFIED` declarations the TypeScript
/// machine patches.
pub const Const:&str =
	Compile::Template!("Configuration/Source/Codegen/Transport.ts");
