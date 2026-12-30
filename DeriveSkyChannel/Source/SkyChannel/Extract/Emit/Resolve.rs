//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Resolve: the expression resolver behind the emit scan.
//!
//! ## Contract
//!
//! - `Resolve_Expression`: the channel target an expression resolves to, when
//!   it resolves.
//! - `Same`: whether two targets name the same wire, prefix or arm set.
//! - `Format_Expression`: the channel target a `format!` macro names.
//!
//! ## Limits
//!
//! - Does not evaluate arguments or run-time values; a `format!` template is
//!   read only up to its first placeholder.
//!
//! Because: consts, tuple helpers, local bindings and call arguments all
//! resolve through one expression reader.

#[path = "Resolve/Format_Expression.rs"]
pub mod Format_Expression;

#[path = "Resolve/Resolve_Expression.rs"]
pub mod Resolve_Expression;

#[path = "Resolve/Same.rs"]
pub mod Same;
