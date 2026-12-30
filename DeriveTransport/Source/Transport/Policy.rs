//! # DeriveTransport::Transport::Policy: the authored transport spelling and classification policy
//!
//! ## Contract
//!
//! - `Unhandled`: the `HandlerRef` module and function a manifest row carries
//!   when the HandlerRegistry has no handler for its wire; it names the
//!   declaration-only state, never a handler that exists.
//! - `ReverseModule`: the `HandlerRef` module of a reverse route row
//!   (`Protocol/Reverse.ts`).
//! - `SurfaceModule`: the `HandlerRef` module of a derived ExtHostRPC protocol
//!   row (`Generated::Surface::RPC`).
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
//! - No hand-counted coverage pins live here: Maintain tests derive expected
//!   counts from the SurfaceDescriptor measurement projection and the owner row
//!   sets (Common::IPC tables, DeriveHandler/DeriveReverse/DeriveTransport
//!   extractors), so added or removed versioned rows pass without hand edits.

#[path = "Policy/Claim.rs"]
pub mod Claim;

#[path = "Policy/Handler.rs"]
pub mod Handler;
