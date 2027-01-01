//! # DeriveTransport::Transport::Policy::Handler::Unhandled: The declaration-only handler marker for a wire with no HandlerRegistry row.
//!
//! ## Contract
//!
//! - `Const`: the declaration-only handler marker for a wire with no
//!   HandlerRegistry row.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Policy::Handler`; the parent
//!   module owns the shared contract.

/// The declaration-only handler marker for a wire with no HandlerRegistry row.
pub const Const: &str = "Unhandled";
