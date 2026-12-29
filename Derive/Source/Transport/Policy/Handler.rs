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

#[path = "Handler/ReverseModule.rs"]
pub mod ReverseModule;

#[path = "Handler/SkyEventModule.rs"]
pub mod SkyEventModule;

#[path = "Handler/Unhandled.rs"]
pub mod Unhandled;

#[path = "Handler/WaterModule.rs"]
pub mod WaterModule;
