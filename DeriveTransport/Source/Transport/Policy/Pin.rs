//! # DeriveTransport::Transport::Policy::Pin: the authored coverage expectations for the derived transport manifest.
//!
//! ## Contract
//!
//! - `ChannelCount`: the Common IPC channel wire count the manifest covers.
//! - `SkyEventCount`: the Common Sky event wire count the manifest covers.
//! - `ReverseRowCount`: the reverse route row count the manifest covers.
//! - `HandlerCount`: the HandlerRegistry row count the manifest covers.
//! - `EffectClaimCount`: the EffectClaims row count the manifest classifies or
//!   resolves.
//! - `ChannelServerCount`: the ChannelServer `CHANNELS` row count the manifest
//!   resolves or classifies.
//!
//! ## Limits
//!
//! - These are authored expectations, not derived values; the Maintain tests
//!   compare them against the derived tables and the source tables.
//!
//! Because: the coverage pins are one authored statement shared by the
//! derivation and its tests.

#[path = "Pin/ChannelCount.rs"]
pub mod ChannelCount;

#[path = "Pin/ChannelServerCount.rs"]
pub mod ChannelServerCount;

#[path = "Pin/EffectClaimCount.rs"]
pub mod EffectClaimCount;

#[path = "Pin/HandlerCount.rs"]
pub mod HandlerCount;

#[path = "Pin/ReverseRowCount.rs"]
pub mod ReverseRowCount;

#[path = "Pin/SkyEventCount.rs"]
pub mod SkyEventCount;
