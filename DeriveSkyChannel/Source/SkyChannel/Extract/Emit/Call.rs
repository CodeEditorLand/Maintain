//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Call: the callee classification of an emitter call.
//!
//! ## Contract
//!
//! - `Notify`: whether one callee expression is `SendNotification::Fn` or
//!   `RelayToSky::Fn`, whose second argument is the channel.
//! - `Emitter`: whether one callee identifier is an emitter call.
//!
//! ## Limits
//!
//! - Matches the callee identifier only; a macro or a function pointer that
//!   emits the channel is invisible.
//!
//! Because: the free-call and method-call visitors share one emitter
//! classification.

#[path = "Call/Emitter.rs"]
pub mod Emitter;

#[path = "Call/Notify.rs"]
pub mod Notify;
