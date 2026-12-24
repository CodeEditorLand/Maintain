//! # Derive::Transport::Policy::Handler: the handler module spellings of the transport manifest.
//!
//! ## Contract
//!
//! - `Unhandled`: the declaration-only handler marker for a wire with no
//!   HandlerRegistry row.
//! - `ReverseModule`: the reverse route handler module.
//! - `WaterModule`: the Water RPC handler module.
//! - `SkyEventModule`: the Sky event handler module.
//!
//! ## Limits
//!
//! - Holds spellings only; `Derive::Transport::Fn::Fn` applies them.
//!
//! Because: every handler module spelling is authored once and shared by the
//! derivation.

pub mod ReverseModule;

pub mod SkyEventModule;

pub mod Unhandled;

pub mod WaterModule;
