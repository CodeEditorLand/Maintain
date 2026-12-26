//! # Codegen::Output::Transport::Constants::Template: the compiled `Transport.ts` skeleton
//!
//! ## Contract
//!
//! - `Const`: compiled `Transport.ts` skeleton (Rest, build time): the authored
//!   types, the empty `CHANNELS`/`CLASSIFIED` declarations and the typed
//!   `ENTRIES_0..ENTRIES_7` chunk declarations with the `ENTRIES` array that
//!   spreads them, all patched or consumed by the TypeScript machine.

/// Compiled `Transport.ts` skeleton (Rest, build time): the authored types, the
/// empty `CHANNELS`/`CLASSIFIED` declarations and the typed
/// `ENTRIES_0..ENTRIES_7` chunk declarations with the `ENTRIES` array that
/// spreads them, all patched or consumed by the TypeScript machine.
pub const Const:&str =
	Compile::Template!("Configuration/Source/Codegen/Transport.ts");
