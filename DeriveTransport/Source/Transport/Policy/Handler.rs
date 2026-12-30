//! # DeriveTransport::Transport::Policy::Handler: the handler module spellings of the transport manifest.
//!
//! ## Contract
//!
//! - `Unhandled`: the declaration-only handler marker for a wire with no
//!   HandlerRegistry row.
//! - `ReverseModule`: the reverse route handler module.
//! - `SurfaceModule`: the generated Surface RPC handler module.
//! - `SkyEventModule`: the Sky event handler module.
//!
//! ## Limits
//!
//! - Holds spellings only; `DeriveTransport::Transport::Fn::Fn` applies them.
//!
//! Because: every handler module spelling is authored once and shared by the
//! derivation.

#[path = "Handler/ReverseModule.rs"]
pub mod ReverseModule;

#[path = "Handler/SkyEventModule.rs"]
pub mod SkyEventModule;

#[path = "Handler/SurfaceModule.rs"]
pub mod SurfaceModule;

#[path = "Handler/Unhandled.rs"]
pub mod Unhandled;
