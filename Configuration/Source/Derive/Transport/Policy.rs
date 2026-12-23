//! # Derive::Transport::Policy: the authored transport spelling and classification policy
//!
//! ## Contract
//!
//! - `Unhandled`: the `HandlerRef` module and function a manifest row carries
//!   when the HandlerRegistry has no handler for its wire; it names the
//!   declaration-only state, never a handler that exists.
//! - `ReverseModule`: the `HandlerRef` module of a reverse route row
//!   (`Protocol/Reverse.ts`).
//! - `WaterModule`: the `HandlerRef` module of a Water RPC row
//!   (`Generated::Water::RPC`).
//! - `SkyEventModule`: the `HandlerRef` module of a Sky event row (`SkyEvent`).
//! - `ClaimPattern`: the classification reason for a `Prefix`, `Suffix` or
//!   `Gate` effect claim that cannot name one transport row.
//! - `ClaimUnreferenced`: the classification reason for an `Exact` effect claim
//!   that names no manifest row.
//! - `MUST NOT` hold a parallel hand list of transport rows: every row is
//!   derived from the source tables; this module holds spellings only.
//!
//! ## Limits
//!
//! - Does not read or write files; the derivation applies these spellings.
//! - The pins (`ChannelCount`, `SkyEventCount`, `ReverseRowCount`,
//!   `HandlerCount`, `EffectClaimCount`, `ChannelServerCount`) are the authored
//!   coverage expectations; the Maintain tests compare them against the derived
//!   tables and the source tables.

/// The declaration-only handler marker for a wire with no HandlerRegistry row.
pub const Unhandled:&str = "Unhandled";

/// The reverse route handler module.
pub const ReverseModule:&str = "Protocol/Reverse.ts";

/// The Water RPC handler module.
pub const WaterModule:&str = "Generated::Water::RPC";

/// The Sky event handler module.
pub const SkyEventModule:&str = "SkyEvent";

/// The classification reason for a pattern effect claim.
pub const ClaimPattern:&str = "ClaimPattern";

/// The classification reason for an exact effect claim with no manifest row.
pub const ClaimUnreferenced:&str = "ClaimWithoutTransportRow";

/// The Common IPC channel wire count the manifest covers.
pub const ChannelCount:usize = 572;

/// The Common Sky event wire count the manifest covers.
pub const SkyEventCount:usize = 186;

/// The reverse route row count the manifest covers.
pub const ReverseRowCount:usize = 688;

/// The HandlerRegistry row count the manifest covers.
pub const HandlerCount:usize = 287;

/// The EffectClaims row count the manifest classifies or resolves.
pub const EffectClaimCount:usize = 659;

/// The ChannelServer `CHANNELS` row count the manifest resolves or classifies.
pub const ChannelServerCount:usize = 76;
