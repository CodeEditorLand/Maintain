//! # Code::Entry::Help: the `?` shortcut for `abilities`
//!
//! ## Contract
//!
//! - `Fn()`: print the form list; the `?` shortcut for `abilities`.
//!
//! ## Limits
//!
//! - One leaf of `Code::Entry`; the parent module owns the shared contract.

/// Print the form list; the `?` shortcut for `abilities`.
pub(crate) fn Fn() { super::Abilities::Fn(); }
